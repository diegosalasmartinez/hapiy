mod audio;
mod com;
mod error;
mod folders;
mod monitors;
mod processes;
mod window_theme;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            monitors::list_monitors,
            monitors::monitor_preview,
            audio::list_audio_devices,
            audio::list_audio_apps,
            folders::default_output_folder,
            folders::open_folder,
            window_theme::apply_window_theme,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Hapiy");
}
