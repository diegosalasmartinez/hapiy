use std::path::Path;
use std::sync::Once;

use windows::Win32::Graphics::Direct3D11::ID3D11Texture2D;
use windows::Win32::Media::MediaFoundation::{
    IMF2DBuffer, IMFAttributes, IMFMediaType, IMFSinkWriter, MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION,
    MF_MT_AAC_PAYLOAD_TYPE, MF_MT_AUDIO_AVG_BYTES_PER_SECOND, MF_MT_AUDIO_BITS_PER_SAMPLE,
    MF_MT_AUDIO_BLOCK_ALIGNMENT, MF_MT_AUDIO_NUM_CHANNELS, MF_MT_AUDIO_SAMPLES_PER_SECOND,
    MF_MT_AVG_BITRATE, MF_MT_DEFAULT_STRIDE, MF_MT_FRAME_RATE, MF_MT_FRAME_SIZE, MF_MT_INTERLACE_MODE,
    MF_MT_MAJOR_TYPE, MF_MT_MPEG2_PROFILE, MF_MT_PIXEL_ASPECT_RATIO, MF_MT_SUBTYPE,
    MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, MF_SINK_WRITER_D3D_MANAGER, MF_TRANSCODE_CONTAINERTYPE,
    MF_VERSION, MFAudioFormat_AAC, MFAudioFormat_PCM, MFCreateAttributes, MFCreateDXGISurfaceBuffer,
    MFCreateMediaType, MFCreateMemoryBuffer, MFCreateSample, MFCreateSinkWriterFromURL,
    MFMediaType_Audio, MFMediaType_Video, MFSTARTUP_FULL, MFStartup, MFTranscodeContainerType_FMPEG4,
    MFVideoFormat_ARGB32, MFVideoFormat_H264, MFVideoInterlace_Progressive, eAVEncH264VProfile_High,
};
use windows::core::{GUID, HSTRING, Interface};

use super::format::{BITS_PER_SAMPLE, BLOCK_ALIGN, CHANNELS, SAMPLE_RATE, frames_to_ticks};
use super::gpu::Gpu;
use crate::error::Result;

/// The mix is the track most people hear, so it gets the encoder's highest bitrate. Windows
/// players also pick the audio track with the highest bitrate, which keeps them on the mix.
const MIX_BYTES_PER_SECOND: u32 = 24_000;
const SOURCE_BYTES_PER_SECOND: u32 = 20_000;
const AAC_LC_PROFILE: u32 = 0x29;
/// About 0.1 bits per pixel per frame: 12 Mbps for 1080p60, sharp text without huge files.
const BITS_PER_PIXEL_FRAME: f64 = 0.1;

pub fn start_media_foundation() {
    static STARTED: Once = Once::new();
    STARTED.call_once(|| {
        let _ = unsafe { MFStartup(MF_VERSION, MFSTARTUP_FULL) };
    });
}

pub struct VideoFormat {
    pub width: u32,
    pub height: u32,
    pub frame_rate: u32,
}

/// Writes H.264 video and AAC audio tracks into a fragmented MP4. Fragments are complete on
/// their own, so a recording interrupted by a crash or power loss stays playable.
pub struct Writer {
    sink: IMFSinkWriter,
    video_stream: u32,
    audio_streams: Vec<u32>,
}

impl Writer {
    /// With `mixed`, the first audio track is the mix of all sources.
    pub fn create(path: &Path, gpu: &Gpu, video: &VideoFormat, audio_tracks: usize, mixed: bool) -> Result<Self> {
        start_media_foundation();
        let attributes = attributes(3)?;
        unsafe {
            attributes.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_FMPEG4)?;
            attributes.SetUINT32(&MF_READWRITE_ENABLE_HARDWARE_TRANSFORMS, 1)?;
            attributes.SetUnknown(&MF_SINK_WRITER_D3D_MANAGER, &gpu.manager)?;
        }
        let sink = unsafe { MFCreateSinkWriterFromURL(&HSTRING::from(path.as_os_str()), None, &attributes) }?;

        let video_stream = unsafe { sink.AddStream(&h264_type(video)?) }?;
        unsafe { sink.SetInputMediaType(video_stream, &bgra_type(video)?, None) }?;

        let audio_streams = (0..audio_tracks)
            .map(|track| {
                let bitrate = if mixed && track > 0 { SOURCE_BYTES_PER_SECOND } else { MIX_BYTES_PER_SECOND };
                let stream = unsafe { sink.AddStream(&aac_type(bitrate)?) }?;
                unsafe { sink.SetInputMediaType(stream, &pcm_type()?, None) }?;
                Ok(stream)
            })
            .collect::<Result<Vec<_>>>()?;

        unsafe { sink.BeginWriting() }?;
        Ok(Self { sink, video_stream, audio_streams })
    }

    pub fn write_video(&self, frame: &ID3D11Texture2D, time: i64, duration: i64) -> Result<()> {
        let buffer = unsafe { MFCreateDXGISurfaceBuffer(&ID3D11Texture2D::IID, frame, 0, false) }?;
        let length = unsafe { buffer.cast::<IMF2DBuffer>()?.GetContiguousLength() }?;
        unsafe { buffer.SetCurrentLength(length) }?;
        let sample = unsafe { MFCreateSample() }?;
        unsafe {
            sample.AddBuffer(&buffer)?;
            sample.SetSampleTime(time)?;
            sample.SetSampleDuration(duration)?;
            self.sink.WriteSample(self.video_stream, &sample)?;
        }
        Ok(())
    }

    pub fn write_audio(&self, track: usize, start_frame: u64, samples: &[i16]) -> Result<()> {
        if samples.is_empty() {
            return Ok(());
        }
        let bytes = std::mem::size_of_val(samples) as u32;
        let buffer = unsafe { MFCreateMemoryBuffer(bytes) }?;
        unsafe {
            let mut data = std::ptr::null_mut();
            buffer.Lock(&mut data, None, None)?;
            std::ptr::copy_nonoverlapping(samples.as_ptr().cast::<u8>(), data, bytes as usize);
            buffer.Unlock()?;
            buffer.SetCurrentLength(bytes)?;
        }

        let frames = samples.len() as u64 / u64::from(CHANNELS);
        let start = frames_to_ticks(start_frame);
        let sample = unsafe { MFCreateSample() }?;
        unsafe {
            sample.AddBuffer(&buffer)?;
            sample.SetSampleTime(start)?;
            sample.SetSampleDuration(frames_to_ticks(start_frame + frames) - start)?;
            self.sink.WriteSample(self.audio_streams[track], &sample)?;
        }
        Ok(())
    }

    pub fn finish(self) -> Result<()> {
        unsafe { self.sink.Finalize() }?;
        Ok(())
    }
}

pub fn attributes(capacity: u32) -> Result<IMFAttributes> {
    let mut attributes = None;
    unsafe { MFCreateAttributes(&mut attributes, capacity) }?;
    Ok(attributes.expect("MFCreateAttributes succeeded without attributes"))
}

fn pack(high: u32, low: u32) -> u64 {
    (u64::from(high) << 32) | u64::from(low)
}

fn media_type(major: &GUID, subtype: &GUID) -> Result<IMFMediaType> {
    let media_type = unsafe { MFCreateMediaType() }?;
    unsafe {
        media_type.SetGUID(&MF_MT_MAJOR_TYPE, major)?;
        media_type.SetGUID(&MF_MT_SUBTYPE, subtype)?;
    }
    Ok(media_type)
}

fn video_type(subtype: &GUID, video: &VideoFormat) -> Result<IMFMediaType> {
    let media_type = media_type(&MFMediaType_Video, subtype)?;
    unsafe {
        media_type.SetUINT32(&MF_MT_INTERLACE_MODE, MFVideoInterlace_Progressive.0 as u32)?;
        media_type.SetUINT64(&MF_MT_FRAME_SIZE, pack(video.width, video.height))?;
        media_type.SetUINT64(&MF_MT_FRAME_RATE, pack(video.frame_rate, 1))?;
        media_type.SetUINT64(&MF_MT_PIXEL_ASPECT_RATIO, pack(1, 1))?;
    }
    Ok(media_type)
}

fn h264_type(video: &VideoFormat) -> Result<IMFMediaType> {
    let media_type = video_type(&MFVideoFormat_H264, video)?;
    let pixels_per_second = f64::from(video.width) * f64::from(video.height) * f64::from(video.frame_rate);
    unsafe {
        media_type.SetUINT32(&MF_MT_AVG_BITRATE, (pixels_per_second * BITS_PER_PIXEL_FRAME) as u32)?;
        media_type.SetUINT32(&MF_MT_MPEG2_PROFILE, eAVEncH264VProfile_High.0 as u32)?;
    }
    Ok(media_type)
}

fn bgra_type(video: &VideoFormat) -> Result<IMFMediaType> {
    let media_type = video_type(&MFVideoFormat_ARGB32, video)?;
    unsafe { media_type.SetUINT32(&MF_MT_DEFAULT_STRIDE, video.width * 4)? };
    Ok(media_type)
}

fn audio_type(subtype: &GUID) -> Result<IMFMediaType> {
    let media_type = media_type(&MFMediaType_Audio, subtype)?;
    unsafe {
        media_type.SetUINT32(&MF_MT_AUDIO_SAMPLES_PER_SECOND, SAMPLE_RATE)?;
        media_type.SetUINT32(&MF_MT_AUDIO_NUM_CHANNELS, u32::from(CHANNELS))?;
        media_type.SetUINT32(&MF_MT_AUDIO_BITS_PER_SAMPLE, u32::from(BITS_PER_SAMPLE))?;
    }
    Ok(media_type)
}

fn aac_type(bytes_per_second: u32) -> Result<IMFMediaType> {
    let media_type = audio_type(&MFAudioFormat_AAC)?;
    unsafe {
        media_type.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, bytes_per_second)?;
        media_type.SetUINT32(&MF_MT_AAC_PAYLOAD_TYPE, 0)?;
        media_type.SetUINT32(&MF_MT_AAC_AUDIO_PROFILE_LEVEL_INDICATION, AAC_LC_PROFILE)?;
    }
    Ok(media_type)
}

fn pcm_type() -> Result<IMFMediaType> {
    let media_type = audio_type(&MFAudioFormat_PCM)?;
    unsafe {
        media_type.SetUINT32(&MF_MT_AUDIO_BLOCK_ALIGNMENT, u32::from(BLOCK_ALIGN))?;
        media_type.SetUINT32(&MF_MT_AUDIO_AVG_BYTES_PER_SECOND, SAMPLE_RATE * u32::from(BLOCK_ALIGN))?;
    }
    Ok(media_type)
}
