mod audio;
mod engine;

use intone_core::{
    BendConfig, DrillConfig, DrillSpec, NoteInfo, PitchClass, PracticeConfig, ScaleKind,
    key_signature, scale_degrees,
};
use serde::Serialize;
use tauri::{Manager, State};

use audio::{AudioStatus, InputDevice};
use engine::{ClickConfig, DrillStarted, Engine, Settings, StepInfo};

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
    engine.drill_stop();
    engine.bend_stop();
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

#[tauri::command]
fn drill_build(engine: State<Engine>, spec: DrillSpec) -> Vec<StepInfo> {
    engine.drill_build(&spec)
}

#[tauri::command]
fn drill_start(
    engine: State<Engine>,
    spec: DrillSpec,
    config: DrillConfig,
    click: ClickConfig,
) -> Result<DrillStarted, String> {
    engine.drill_start(spec, config, click)
}

#[tauri::command]
fn drill_stop(engine: State<Engine>) {
    engine.drill_stop();
}

#[tauri::command]
fn drill_skip(engine: State<Engine>) {
    engine.drill_skip();
}

#[tauri::command]
fn play_notes(engine: State<Engine>, written: Vec<i32>, note_secs: f64) -> Result<(), String> {
    engine.play_notes(written, note_secs)
}

#[tauri::command]
fn bend_start(engine: State<Engine>, config: BendConfig) -> Result<(), String> {
    engine.bend_start(config)
}

#[tauri::command]
fn bend_stop(engine: State<Engine>) {
    engine.bend_stop();
}

#[tauri::command]
fn bend_skip(engine: State<Engine>) {
    engine.bend_skip();
}

#[tauri::command]
fn bend_reference(engine: State<Engine>, config: BendConfig) -> Result<(), String> {
    engine.bend_reference(config)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ScaleDegree {
    note: NoteInfo,
    degree: &'static str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ScaleInfo {
    key_signature: Option<i8>,
    degrees: Vec<ScaleDegree>,
}

#[tauri::command]
fn scale_info(engine: State<Engine>, root: PitchClass, scale: ScaleKind, octave: i8) -> ScaleInfo {
    let naming = engine.settings().naming;
    let labels = scale.shape().degrees;
    ScaleInfo {
        key_signature: key_signature(root, scale),
        degrees: scale_degrees(root, scale)
            .into_iter()
            .zip(labels.iter())
            .map(|((pc, carry), &degree)| ScaleDegree {
                note: NoteInfo::from_note(pc.at_octave(octave + carry), naming),
                degree,
            })
            .collect(),
    }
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
            play_reference,
            drill_build,
            drill_start,
            drill_stop,
            drill_skip,
            play_notes,
            scale_info,
            bend_start,
            bend_stop,
            bend_skip,
            bend_reference
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
