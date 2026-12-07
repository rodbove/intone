mod audio;
mod engine;

use tauri::{Manager, State};

use audio::{AudioStatus, InputDevice};
use engine::Engine;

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
fn set_gate(engine: State<Engine>, db: f64) {
    engine.set_gate(db);
}

#[tauri::command]
fn set_a4(engine: State<Engine>, hz: f64) {
    engine.set_a4(hz);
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
            set_gate,
            set_a4
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
