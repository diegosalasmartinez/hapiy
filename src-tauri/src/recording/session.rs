use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, channel, sync_channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use serde::Deserialize;

use super::audio_source::{AudioChunk, AudioSource, SourceKind};
use super::clock::{self, TICKS_PER_SECOND};
use super::format::CHANNELS;
use super::gpu::Gpu;
use super::mixer::Mixer;
use super::screen::ScreenCapture;
use super::timebase::Timebase;
use super::writer::{VideoFormat, Writer};
use super::files;
use crate::com::ComGuard;
use crate::error::{Error, Result};

/// After a stall longer than this, the frame clock jumps ahead instead of writing a burst of
/// stale frames.
const MAX_LATE_FRAMES: i64 = 4;

const MIXED_TRACK: usize = 0;

/// How often the recording thread checks for a resume while paused.
const PAUSED_POLL: Duration = Duration::from_millis(5);

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingRequest {
    monitor_id: u32,
    frame_rate: u32,
    folder: PathBuf,
    sources: Vec<SourceRequest>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum SourceRequest {
    System { device_id: Option<String> },
    Microphone {
        device_id: Option<String>,
        #[serde(default)]
        boost_db: f32,
    },
    App { pid: u32 },
}

/// Beyond this, room noise rises as much as the voice and a closer microphone works better.
const MAX_BOOST_DB: f32 = 12.0;

impl SourceRequest {
    pub fn kind(&self) -> SourceKind {
        match self {
            Self::System { device_id } => SourceKind::Output { device_id: device_id.clone() },
            Self::Microphone { device_id, boost_db } => SourceKind::Input {
                device_id: device_id.clone(),
                gain: 10f32.powf(boost_db.clamp(0.0, MAX_BOOST_DB) / 20.0),
            },
            Self::App { pid } => SourceKind::App { pid: *pid },
        }
    }
}

/// System sound already contains every app, so mixing app tracks on top of it would play
/// them twice. With system sound off, the mix is built from the microphone and the apps.
fn mixed_sources(sources: &[SourceRequest]) -> Vec<usize> {
    let has_system = sources.iter().any(|source| matches!(source, SourceRequest::System { .. }));
    sources
        .iter()
        .enumerate()
        .filter(|(_, source)| !has_system || !matches!(source, SourceRequest::App { .. }))
        .map(|(index, _)| index)
        .collect()
}

pub struct Recording {
    stop: Arc<AtomicBool>,
    timebase: Arc<Timebase>,
    thread: JoinHandle<Result<PathBuf>>,
}

impl Recording {
    pub fn start(request: RecordingRequest) -> Result<Self> {
        std::fs::create_dir_all(&request.folder)?;
        let target = files::new_recording_path(&request.folder);
        let stop = Arc::new(AtomicBool::new(false));
        let (ready_tx, ready_rx) = sync_channel(1);

        let thread_stop = stop.clone();
        let thread = thread::Builder::new()
            .name("recording".into())
            .spawn(move || record(request, target, thread_stop, ready_tx))?;

        match ready_rx.recv() {
            Ok(Ok(timebase)) => Ok(Self { stop, timebase, thread }),
            Ok(Err(error)) => Err(error),
            Err(_) => Err(thread.join().map_err(|_| Error::Task)?.err().unwrap_or(Error::Task)),
        }
    }

    pub fn pause(&self) {
        self.timebase.pause(clock::now());
    }

    pub fn resume(&self) {
        self.timebase.resume(clock::now());
    }

    pub fn stop(self) -> Result<PathBuf> {
        self.stop.store(true, Ordering::SeqCst);
        self.thread.join().map_err(|_| Error::Task)?
    }
}

fn record(request: RecordingRequest, target: PathBuf, stop: Arc<AtomicBool>, ready: SyncSender<Result<Arc<Timebase>>>) -> Result<PathBuf> {
    let _com = ComGuard::new();
    let partial = files::partial_path(&target);

    let setup = || -> Result<_> {
        let gpu = Gpu::new()?;
        let capture = ScreenCapture::start(&gpu, request.monitor_id)?;
        let (width, height) = capture.size();
        let video = VideoFormat { width, height, frame_rate: request.frame_rate };

        let mix = (request.sources.len() > 1).then(|| mixed_sources(&request.sources));
        let audio_tracks = request.sources.len() + usize::from(mix.is_some());
        let writer = Writer::create(&partial, &gpu, &video, audio_tracks, mix.is_some())?;

        let timebase = Arc::new(Timebase::new(clock::now()));
        let (chunks_tx, chunks_rx) = channel();
        let sources = request
            .sources
            .iter()
            .enumerate()
            .map(|(track, source)| AudioSource::start(track, source.kind(), timebase.clone(), chunks_tx.clone()))
            .collect::<Result<Vec<_>>>()?;

        Ok((gpu, capture, writer, sources, chunks_rx, mix.map(Mixer::new), timebase))
    };

    let (gpu, mut capture, writer, sources, chunks, mut mixer, timebase) = match setup() {
        Ok(parts) => parts,
        Err(error) => {
            let _ = std::fs::remove_file(&partial);
            let _ = ready.send(Err(error));
            return Err(Error::Task);
        }
    };
    let _ = ready.send(Ok(timebase.clone()));

    // Most players only play the first audio track, so the mix goes first and every source
    // follows on its own track.
    let first_source_track = usize::from(mixer.is_some());
    let write_chunk = |mixer: &mut Option<Mixer>, chunk: AudioChunk| -> Result<()> {
        writer.write_audio(first_source_track + chunk.track, chunk.span.start_frame, &chunk.span.samples)?;
        if let Some(mixer) = mixer {
            mixer.push(chunk.track, &chunk.span.samples);
            if let Some((start, samples)) = mixer.take() {
                writer.write_audio(MIXED_TRACK, start / u64::from(CHANNELS), &samples)?;
            }
        }
        Ok(())
    };

    let frame_ticks = TICKS_PER_SECOND / i64::from(request.frame_rate);
    let mut frame_index = 0i64;
    let outcome = (|| -> Result<()> {
        while !stop.load(Ordering::SeqCst) {
            for chunk in chunks.try_iter() {
                write_chunk(&mut mixer, chunk)?;
            }

            if timebase.is_paused() {
                thread::sleep(PAUSED_POLL);
                continue;
            }

            let due = frame_index * frame_ticks;
            let elapsed = timebase.elapsed(clock::now());
            if elapsed < due {
                thread::sleep(Duration::from_micros(((due - elapsed) / 10).clamp(100, 2_000) as u64));
                continue;
            }
            if elapsed - due > MAX_LATE_FRAMES * frame_ticks {
                frame_index = elapsed / frame_ticks;
            }
            let frame = capture.refresh(&gpu)?;
            writer.write_video(frame, frame_index * frame_ticks, frame_ticks)?;
            frame_index += 1;
        }
        Ok(())
    })();

    let length = frame_index * frame_ticks;
    for source in sources {
        source.stop(length);
    }
    drain(&chunks, |chunk| write_chunk(&mut mixer, chunk));
    if let Some((start, samples)) = mixer.as_mut().and_then(Mixer::finish) {
        let _ = writer.write_audio(MIXED_TRACK, start / u64::from(CHANNELS), &samples);
    }
    drop(capture);
    writer.finish()?;
    outcome?;

    Ok(files::finish_recording(&partial, &target))
}

fn drain(chunks: &Receiver<AudioChunk>, mut write: impl FnMut(AudioChunk) -> Result<()>) {
    for chunk in chunks.try_iter() {
        let _ = write(chunk);
    }
}

pub fn recover(folder: &Path) -> Vec<PathBuf> {
    files::partial_recordings(folder)
        .into_iter()
        .map(|partial| {
            let target = files::unique_path(&files::target_for_partial(&partial));
            files::finish_recording(&partial, &target)
        })
        .collect()
}

