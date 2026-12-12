use std::path::Path;

use windows::Win32::Media::MediaFoundation::{
    MF_E_INVALIDSTREAMNUMBER, MF_SOURCE_READER_ALL_STREAMS, MF_SOURCE_READER_ANY_STREAM,
    MF_SOURCE_READERF_ENDOFSTREAM, MF_TRANSCODE_CONTAINERTYPE, MFCreateSinkWriterFromURL,
    MFCreateSourceReaderFromURL, MFTranscodeContainerType_MPEG4,
};
use windows::core::HSTRING;

use super::writer::{attributes, start_media_foundation};
use crate::error::Result;

/// Rewrites a fragmented MP4 as a regular MP4 without re-encoding. Some players and editors
/// only read regular MP4 files; copying the streams takes seconds even for long recordings.
pub fn to_regular_mp4(source: &Path, target: &Path) -> Result<()> {
    start_media_foundation();
    let reader = unsafe { MFCreateSourceReaderFromURL(&HSTRING::from(source.as_os_str()), None) }?;
    unsafe { reader.SetStreamSelection(MF_SOURCE_READER_ALL_STREAMS.0 as u32, true) }?;

    let writer_attributes = attributes(1)?;
    unsafe { writer_attributes.SetGUID(&MF_TRANSCODE_CONTAINERTYPE, &MFTranscodeContainerType_MPEG4) }?;
    let writer = unsafe { MFCreateSinkWriterFromURL(&HSTRING::from(target.as_os_str()), None, &writer_attributes) }?;

    let mut streams = Vec::new();
    for index in 0.. {
        match unsafe { reader.GetNativeMediaType(index, 0) } {
            Ok(media_type) => streams.push(unsafe { writer.AddStream(&media_type) }?),
            Err(error) if error.code() == MF_E_INVALIDSTREAMNUMBER => break,
            Err(error) => return Err(error.into()),
        }
    }

    unsafe { writer.BeginWriting() }?;
    let mut ended = 0;
    while ended < streams.len() {
        let mut index = 0u32;
        let mut flags = 0u32;
        let mut sample = None;
        unsafe {
            reader.ReadSample(
                MF_SOURCE_READER_ANY_STREAM.0 as u32,
                0,
                Some(&mut index),
                Some(&mut flags),
                None,
                Some(&mut sample),
            )
        }?;
        if let Some(sample) = sample {
            unsafe { writer.WriteSample(streams[index as usize], &sample) }?;
        }
        if flags & MF_SOURCE_READERF_ENDOFSTREAM.0 as u32 != 0 {
            ended += 1;
        }
    }
    unsafe { writer.Finalize() }?;
    Ok(())
}
