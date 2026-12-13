use std::sync::Arc;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc::{Sender, SyncSender, sync_channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use windows::Win32::Foundation::{E_FAIL, E_OUTOFMEMORY};
use windows::Win32::Media::Audio::{
    AUDCLNT_BUFFERFLAGS_SILENT, AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM,
    AUDCLNT_STREAMFLAGS_LOOPBACK, AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
    AUDIOCLIENT_ACTIVATION_PARAMS, AUDIOCLIENT_ACTIVATION_PARAMS_0,
    AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK, AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS,
    ActivateAudioInterfaceAsync, IActivateAudioInterfaceAsyncOperation,
    IActivateAudioInterfaceCompletionHandler, IActivateAudioInterfaceCompletionHandler_Impl,
    IAudioCaptureClient, IAudioClient, IMMDeviceEnumerator, MMDeviceEnumerator,
    PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE, VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
    WAVE_FORMAT_PCM, WAVEFORMATEX, eCapture, eConsole, eRender,
};
use windows::Win32::System::Com::StructuredStorage::{
    PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0,
};
use windows::Win32::System::Com::{BLOB, CLSCTX_ALL, CoCreateInstance, CoTaskMemAlloc};
use windows::Win32::System::Variant::VT_BLOB;
use windows::core::{HRESULT, HSTRING, IUnknown, Interface, Ref, implement};

use super::clock;
use super::format::{BITS_PER_SAMPLE, BLOCK_ALIGN, CHANNELS, SAMPLE_RATE, ticks_to_frames};
use super::timebase::Timebase;
use super::timeline::{Span, Timeline};
use crate::com::ComGuard;
use crate::error::{Error, Result};

const POLL_INTERVAL: Duration = Duration::from_millis(10);
const BUFFER_TICKS: i64 = clock::TICKS_PER_SECOND;
/// Silence is only written this far behind real time, so late packets still find their place.
const SILENCE_LAG_FRAMES: u64 = SAMPLE_RATE as u64 / 10;
const RUNNING: i64 = i64::MIN;

#[derive(Clone, Debug)]
pub enum SourceKind {
    Output { device_id: Option<String> },
    /// `gain` multiplies every sample; 1.0 keeps the device's level.
    Input { device_id: Option<String>, gain: f32 },
    App { pid: u32 },
}

pub struct AudioChunk {
    pub track: usize,
    pub span: Span,
}

pub struct AudioSource {
    end: Arc<AtomicI64>,
    timebase: Arc<Timebase>,
    thread: Option<JoinHandle<()>>,
}

impl AudioSource {
    pub fn start(track: usize, kind: SourceKind, timebase: Arc<Timebase>, output: Sender<AudioChunk>) -> Result<Self> {
        let end = Arc::new(AtomicI64::new(RUNNING));
        let (ready_tx, ready_rx) = sync_channel(1);
        let thread_end = end.clone();
        let thread_timebase = timebase.clone();
        let thread = thread::Builder::new()
            .name(format!("audio-{track}"))
            .spawn(move || run(track, kind, thread_timebase, thread_end, output, ready_tx))?;

        ready_rx.recv().map_err(|_| Error::Task)??;
        Ok(Self { end, timebase, thread: Some(thread) })
    }

    /// Ends the track at `length`, a position in the recording, so every track has the same
    /// length as the video.
    pub fn stop(mut self, length: i64) {
        self.end.store(length, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for AudioSource {
    fn drop(&mut self) {
        if let Some(thread) = self.thread.take() {
            self.end.store(self.timebase.elapsed(clock::now()), Ordering::SeqCst);
            let _ = thread.join();
        }
    }
}

fn run(
    track: usize,
    kind: SourceKind,
    timebase: Arc<Timebase>,
    end: Arc<AtomicI64>,
    output: Sender<AudioChunk>,
    ready: SyncSender<Result<()>>,
) {
    let _com = ComGuard::new();
    // A device that fails mid-recording turns `capture` into `None`: its track continues as
    // silence instead of ending early or stopping the recording.
    let mut capture = match Capture::open(&kind) {
        Ok(capture) => {
            let _ = ready.send(Ok(()));
            Some(capture)
        }
        Err(error) => {
            let _ = ready.send(Err(error));
            return;
        }
    };

    let mut timeline = Timeline::default();
    let send = |spans: Vec<Span>| {
        for span in spans {
            let _ = output.send(AudioChunk { track, span });
        }
    };

    loop {
        let end = end.load(Ordering::SeqCst);
        if let Some(active) = &capture {
            // Sound captured during a pause is dropped, so the recording continues where it
            // stopped instead of leaving a gap.
            let read = active.drain(|qpc_position, samples| match qpc_position {
                Some(qpc) => {
                    if let Some(position) = timebase.position(qpc) {
                        send(timeline.place(Some(ticks_to_frames(position)), samples));
                    }
                }
                None if !timebase.is_paused() => send(timeline.place(None, samples)),
                None => {}
            });
            if read.is_err() {
                capture = None;
            }
        }

        if end != RUNNING {
            send(timeline.pad_to(ticks_to_frames(end)).into_iter().collect());
            break;
        }
        let behind = ticks_to_frames(timebase.elapsed(clock::now())).saturating_sub(SILENCE_LAG_FRAMES);
        send(timeline.pad_to(behind).into_iter().collect());
        thread::sleep(POLL_INTERVAL);
    }
}

/// A started WASAPI capture stream delivering 16-bit 48 kHz stereo.
pub struct Capture {
    client: IAudioClient,
    reader: IAudioCaptureClient,
    gain: f32,
}

impl Capture {
    pub fn open(kind: &SourceKind) -> Result<Self> {
        let format = wave_format();
        let gain = match kind {
            SourceKind::Input { gain, .. } => *gain,
            _ => 1.0,
        };
        let (client, flags) = match kind {
            SourceKind::Output { device_id } => (
                endpoint_client(device_id.as_deref(), true)?,
                AUDCLNT_STREAMFLAGS_LOOPBACK
                    | AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM
                    | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
            ),
            SourceKind::Input { device_id, .. } => (
                endpoint_client(device_id.as_deref(), false)?,
                AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY,
            ),
            SourceKind::App { pid } => (process_loopback_client(*pid)?, AUDCLNT_STREAMFLAGS_LOOPBACK),
        };

        unsafe { client.Initialize(AUDCLNT_SHAREMODE_SHARED, flags, BUFFER_TICKS, 0, &format, None) }?;
        let reader = unsafe { client.GetService::<IAudioCaptureClient>() }?;
        unsafe { client.Start() }?;
        Ok(Self { client, reader, gain })
    }

    /// Hands every packet captured so far to `packet`, with its QPC time when Windows knows it.
    pub fn drain(&self, mut packet: impl FnMut(Option<i64>, Vec<i16>)) -> Result<()> {
        while unsafe { self.reader.GetNextPacketSize() }? > 0 {
            let mut data = std::ptr::null_mut();
            let mut frames = 0u32;
            let mut flags = 0u32;
            let mut qpc_position = 0u64;
            unsafe { self.reader.GetBuffer(&mut data, &mut frames, &mut flags, None, Some(&mut qpc_position)) }?;

            let length = frames as usize * usize::from(CHANNELS);
            let silent = flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || data.is_null();
            let samples = if silent {
                vec![0; length]
            } else {
                let raw = unsafe { std::slice::from_raw_parts(data as *const i16, length) };
                if self.gain == 1.0 {
                    raw.to_vec()
                } else {
                    raw.iter()
                        .map(|&sample| (f32::from(sample) * self.gain).clamp(f32::from(i16::MIN), f32::from(i16::MAX)) as i16)
                        .collect()
                }
            };
            unsafe { self.reader.ReleaseBuffer(frames) }?;

            packet((qpc_position != 0).then_some(qpc_position as i64), samples);
        }
        Ok(())
    }
}

impl Drop for Capture {
    fn drop(&mut self) {
        let _ = unsafe { self.client.Stop() };
    }
}

fn wave_format() -> WAVEFORMATEX {
    WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: CHANNELS,
        nSamplesPerSec: SAMPLE_RATE,
        nAvgBytesPerSec: SAMPLE_RATE * u32::from(BLOCK_ALIGN),
        nBlockAlign: BLOCK_ALIGN,
        wBitsPerSample: BITS_PER_SAMPLE,
        cbSize: 0,
    }
}

fn endpoint_client(device_id: Option<&str>, output: bool) -> Result<IAudioClient> {
    let enumerator: IMMDeviceEnumerator = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }?;
    let device = match device_id {
        Some(id) => unsafe { enumerator.GetDevice(&HSTRING::from(id)) },
        None => unsafe { enumerator.GetDefaultAudioEndpoint(if output { eRender } else { eCapture }, eConsole) },
    }?;
    Ok(unsafe { device.Activate(CLSCTX_ALL, None) }?)
}

#[implement(IActivateAudioInterfaceCompletionHandler)]
struct ActivationHandler {
    done: SyncSender<()>,
}

impl IActivateAudioInterfaceCompletionHandler_Impl for ActivationHandler_Impl {
    fn ActivateCompleted(&self, _operation: Ref<IActivateAudioInterfaceAsyncOperation>) -> windows::core::Result<()> {
        let _ = self.done.send(());
        Ok(())
    }
}

/// Process loopback records one app and every process it started, such as a browser's audio
/// helper (Windows 10 2004 and later).
fn process_loopback_client(pid: u32) -> Result<IAudioClient> {
    let size = size_of::<AUDIOCLIENT_ACTIVATION_PARAMS>();
    // Windows does not let go of this blob when activation returns: a stack value corrupts the
    // heap. The block is allocated with COM's allocator and deliberately never freed here.
    let params = unsafe { CoTaskMemAlloc(size) }.cast::<AUDIOCLIENT_ACTIVATION_PARAMS>();
    if params.is_null() {
        return Err(Error::Windows(E_OUTOFMEMORY.into()));
    }
    unsafe {
        params.write(AUDIOCLIENT_ACTIVATION_PARAMS {
            ActivationType: AUDIOCLIENT_ACTIVATION_TYPE_PROCESS_LOOPBACK,
            Anonymous: AUDIOCLIENT_ACTIVATION_PARAMS_0 {
                ProcessLoopbackParams: AUDIOCLIENT_PROCESS_LOOPBACK_PARAMS {
                    TargetProcessId: pid,
                    ProcessLoopbackMode: PROCESS_LOOPBACK_MODE_INCLUDE_TARGET_PROCESS_TREE,
                },
            },
        });
    }
    let variant = PROPVARIANT {
        Anonymous: PROPVARIANT_0 {
            Anonymous: std::mem::ManuallyDrop::new(PROPVARIANT_0_0 {
                vt: VT_BLOB,
                Anonymous: PROPVARIANT_0_0_0 {
                    blob: BLOB { cbSize: size as u32, pBlobData: params.cast() },
                },
                ..Default::default()
            }),
        },
    };

    let (done_tx, done_rx) = sync_channel(1);
    let handler: IActivateAudioInterfaceCompletionHandler = ActivationHandler { done: done_tx }.into();
    let operation = unsafe {
        ActivateAudioInterfaceAsync(
            VIRTUAL_AUDIO_DEVICE_PROCESS_LOOPBACK,
            &IAudioClient::IID,
            Some(&variant),
            &handler,
        )
    }?;
    done_rx.recv_timeout(Duration::from_secs(5)).map_err(|_| Error::Windows(E_FAIL.into()))?;

    let mut result = HRESULT::default();
    let mut activated: Option<IUnknown> = None;
    unsafe { operation.GetActivateResult(&mut result, &mut activated) }?;
    result.ok()?;
    Ok(activated.ok_or_else(|| Error::Windows(E_FAIL.into()))?.cast()?)
}
