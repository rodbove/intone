mod audio;
mod engine;

use tauri::{Manager, State};

use audio::{AudioStatus, InputDevice};
use engine::{Engine, Settings};

#[tauri::command]
fn list_input_devices() -> Result<Vec<InputDevice>, String> {
    audio::list_input_devices()
}

#[tauri::command]
fn select_input(
    engine: State<Engine>,
    device_id: Option<String>,
    channel: u16,
) -> Result<AudioStatus, String> {
    engine.open(device_id, channel)
}

#[tauri::command]
fn audio_status(engine: State<Engine>) -> Option<AudioStatus> {
    engine.status()
}

#[tauri::command]
fn get_settings(engine: State<Engine>) -> Settings {
    engine.settings()
}

#[tauri::command]
fn set_settings(engine: State<Engine>, settings: Settings) {
    engine.set_settings(settings);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            app.manage(Engine::start(app.handle().clone()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_input_devices,
            select_input,
            audio_status,
            get_settings,
            set_settings
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
