mod audio;
mod com;
mod error;
mod folders;
mod monitors;
mod processes;
mod recording;
mod window_theme;

use tauri::Emitter;
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

/// Ctrl+Alt+R works while another app has focus and, unlike Ctrl+Shift+R, does not take over
/// the browser's hard-reload shortcut.
fn record_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyR)
}

fn pause_shortcut() -> Shortcut {
    Shortcut::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::KeyP)
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state != ShortcutState::Pressed {
                        return;
                    }
                    if shortcut == &record_shortcut() {
                        let _ = app.emit("record-shortcut", ());
                    } else if shortcut == &pause_shortcut() {
                        let _ = app.emit("pause-shortcut", ());
                    }
                })
                .build(),
        )
        .manage(recording::Recorder::default())
        .manage(recording::LevelMeter::default())
        .setup(|app| {
            // Another app may own a shortcut; recording still works from the buttons.
            let _ = app.global_shortcut().register(record_shortcut());
            let _ = app.global_shortcut().register(pause_shortcut());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            monitors::list_monitors,
            monitors::monitor_preview,
            audio::list_audio_devices,
            audio::list_audio_apps,
            folders::default_output_folder,
            folders::open_folder,
            window_theme::apply_window_theme,
            recording::start_recording,
            recording::stop_recording,
            recording::pause_recording,
            recording::resume_recording,
            recording::recover_recordings,
            recording::levels::watch_levels,
        ])
        .run(tauri::generate_context!())
        .expect("failed to start Hapiy");
}
