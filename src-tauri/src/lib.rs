mod audio;
mod engine;

use intone_core::PracticeConfig;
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

#[tauri::command]
fn practice_start(engine: State<Engine>, config: PracticeConfig) {
    engine.with_practice(|p| p.start(config));
}

#[tauri::command]
fn practice_stop(engine: State<Engine>) {
    engine.with_practice(|p| p.stop());
}

#[tauri::command]
fn practice_skip(engine: State<Engine>) {
    engine.with_practice(|p| p.skip());
}

#[tauri::command]
fn practice_reset_score(engine: State<Engine>) {
    engine.with_practice(|p| p.reset_score());
}

#[tauri::command]
fn practice_set_config(engine: State<Engine>, config: PracticeConfig) {
    engine.with_practice(|p| p.set_config(config));
}

#[tauri::command]
fn play_reference(engine: State<Engine>) -> Result<(), String> {
    engine.play_reference()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .setup(|app| {
            app.manage(Engine::start(app.handle().clone()));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_input_devices,
            select_input,
            audio_status,
            get_settings,
            set_settings,
            practice_start,
            practice_stop,
            practice_skip,
            practice_reset_score,
            practice_set_config,
            play_reference
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
