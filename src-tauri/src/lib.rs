mod audio;
mod com;
mod error;
mod monitors;
mod processes;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            monitors::list_monitors,
            monitors::monitor_preview,
            audio::list_audio_devices,
            audio::list_audio_apps,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Hapiy");
}
