mod audio_source;
mod clock;
mod files;
mod finalize;
mod format;
mod gpu;
mod mixer;
mod screen;
mod session;
mod timeline;
mod writer;

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use tauri::{State, WebviewWindow};
use windows::Win32::UI::WindowsAndMessaging::{SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE};

use crate::error::{Error, Result, blocking};
use session::{Recording, RecordingRequest};

#[derive(Default)]
pub struct Recorder(Arc<Mutex<Option<Recording>>>);

#[tauri::command]
pub async fn start_recording(recorder: State<'_, Recorder>, request: RecordingRequest) -> Result<()> {
    let slot = recorder.0.clone();
    blocking(move || {
        let mut current = slot.lock().map_err(|_| Error::Task)?;
        if current.is_some() {
            return Err(Error::AlreadyRecording);
        }
        *current = Some(Recording::start(request)?);
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn stop_recording(recorder: State<'_, Recorder>) -> Result<PathBuf> {
    let slot = recorder.0.clone();
    blocking(move || {
        let recording = slot.lock().map_err(|_| Error::Task)?.take().ok_or(Error::NotRecording)?;
        recording.stop()
    })
    .await
}

/// Finishes recordings that were interrupted by a crash or power loss.
#[tauri::command]
pub async fn recover_recordings(folder: PathBuf) -> Result<Vec<PathBuf>> {
    blocking(move || Ok(session::recover(&folder))).await
}

/// Keeps Hapiy out of its own recordings and screen preview.
pub fn exclude_from_capture(window: &WebviewWindow) -> Result<()> {
    unsafe { SetWindowDisplayAffinity(window.hwnd()?, WDA_EXCLUDEFROMCAPTURE) }?;
    Ok(())
}
