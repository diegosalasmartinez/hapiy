use std::path::PathBuf;

use tauri::{AppHandle, Manager};
use tauri_plugin_opener::OpenerExt;

use crate::error::Result;

const FOLDER_NAME: &str = "Hapiy";

#[tauri::command]
pub fn default_output_folder(app: AppHandle) -> Result<PathBuf> {
    Ok(app.path().video_dir()?.join(FOLDER_NAME))
}

/// Recordings may not exist yet, so the folder is created before it is shown.
#[tauri::command]
pub fn open_folder(app: AppHandle, path: PathBuf) -> Result<()> {
    std::fs::create_dir_all(&path)?;
    app.opener().open_path(path.to_string_lossy(), None::<&str>)?;
    Ok(())
}
