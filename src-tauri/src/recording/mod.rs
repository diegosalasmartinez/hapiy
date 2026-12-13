mod audio_source;
mod clock;
mod files;
mod finalize;
mod format;
mod gpu;
pub mod levels;
mod mixer;
mod screen;
mod session;
mod timebase;
mod timeline;
mod writer;

use std::path::PathBuf;
use std::sync::mpsc::sync_channel;
use std::sync::{Arc, Mutex};

use tauri::{State, WebviewWindow};
use windows::Win32::UI::WindowsAndMessaging::{
    SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE, WINDOW_DISPLAY_AFFINITY,
};

use crate::error::{Error, Result, blocking};
pub use levels::LevelMeter;
use session::{Recording, RecordingRequest};

#[derive(Default)]
pub struct Recorder(Arc<Mutex<Option<Recording>>>);

#[tauri::command]
pub async fn start_recording(
    window: WebviewWindow,
    recorder: State<'_, Recorder>,
    request: RecordingRequest,
) -> Result<()> {
    let slot = recorder.0.clone();
    blocking(move || {
        let mut current = slot.lock().map_err(|_| Error::Task)?;
        if current.is_some() {
            return Err(Error::AlreadyRecording);
        }
        set_capture_affinity(&window, WDA_EXCLUDEFROMCAPTURE)?;
        match Recording::start(request) {
            Ok(recording) => {
                *current = Some(recording);
                Ok(())
            }
            Err(error) => {
                let _ = set_capture_affinity(&window, WDA_NONE);
                Err(error)
            }
        }
    })
    .await
}

#[tauri::command]
pub async fn stop_recording(window: WebviewWindow, recorder: State<'_, Recorder>) -> Result<PathBuf> {
    let slot = recorder.0.clone();
    blocking(move || {
        let recording = slot.lock().map_err(|_| Error::Task)?.take().ok_or(Error::NotRecording)?;
        let saved = recording.stop();
        let _ = set_capture_affinity(&window, WDA_NONE);
        saved
    })
    .await
}

#[tauri::command]
pub async fn pause_recording(recorder: State<'_, Recorder>) -> Result<()> {
    with_recording(&recorder, Recording::pause).await
}

#[tauri::command]
pub async fn resume_recording(recorder: State<'_, Recorder>) -> Result<()> {
    with_recording(&recorder, Recording::resume).await
}

async fn with_recording(recorder: &Recorder, action: fn(&Recording)) -> Result<()> {
    let slot = recorder.0.clone();
    blocking(move || {
        action(slot.lock().map_err(|_| Error::Task)?.as_ref().ok_or(Error::NotRecording)?);
        Ok(())
    })
    .await
}

/// Finishes recordings that were interrupted by a crash or power loss.
#[tauri::command]
pub async fn recover_recordings(folder: PathBuf) -> Result<Vec<PathBuf>> {
    blocking(move || Ok(session::recover(&folder))).await
}

/// Hapiy stays out of its own recordings, but outside a recording it must show up in
/// screenshots like any other window. Waiting for the window's thread to apply the change
/// keeps Hapiy out of the first frames.
fn set_capture_affinity(window: &WebviewWindow, affinity: WINDOW_DISPLAY_AFFINITY) -> Result<()> {
    let (done_tx, done_rx) = sync_channel(1);
    let target = window.clone();
    window.run_on_main_thread(move || {
        let applied = target
            .hwnd()
            .map_err(Error::from)
            .and_then(|hwnd| unsafe { SetWindowDisplayAffinity(hwnd, affinity) }.map_err(Error::from));
        let _ = done_tx.send(applied);
    })?;
    done_rx.recv().map_err(|_| Error::Task)?
}
