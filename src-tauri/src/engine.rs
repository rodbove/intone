use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use intone_core::{
    BendConfig, BendPhase, BendTrainer, Drill, DrillConfig, DrillPhase, DrillSpec, DrillSummary,
    Instrument, Naming, NoteInfo, NoteTracker, Pacing, Phase, Practice, PracticeConfig, RepResult,
    Score, Spelling, Steadiness, SteadinessStats, StepResult, Yin, build_steps, cents_from,
    freq_to_midi, midi_to_freq, rms_db,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::audio::{self, AudioStatus, Capture, SampleRing};

const TICK: Duration = Duration::from_millis(25);
const RING_SIZE: usize = 16384;
const LEVEL_WINDOW: usize = 2048;
const MIN_CLARITY: f64 = 0.8;
const BEND_CLARITY: f64 = 0.6;
const BEND_SMOOTHING: f64 = 0.4;
const BEND_TONE_SECS: f64 = 1.0;
const STEADINESS_FRAMES: usize = 80;
const STEADINESS_MIN: usize = 10;
const TONE_SECS: f64 = 1.3;
const TONE_MUTE_TAIL: f64 = 0.4;

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub instrument: Instrument,
    pub spelling: Spelling,
    pub naming: Naming,
    pub a4: f64,
    pub gate_db: f64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            instrument: Instrument::AltoSax,
            spelling: Spelling::Flats,
            naming: Naming::Letters,
            a4: 440.0,
            gate_db: -50.0,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameEvent {
    pub level_db: f64,
    pub gate_db: f64,
    pub frequency: Option<f64>,
    pub clarity: Option<f64>,
    pub midi: Option<i32>,
    pub cents: Option<f64>,
    pub concert: Option<NoteInfo>,
    pub written: Option<NoteInfo>,
    pub steadiness: Option<SteadinessStats>,
    pub practice: PracticeView,
    pub drill: DrillView,
    pub bend: BendView,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BendView {
    pub running: bool,
    pub phase: BendPhase,
    pub rep: u32,
    pub target: f64,
    pub cents: Option<f64>,
    pub base: NoteInfo,
    pub bend_note: Option<NoteInfo>,
    pub results: Vec<RepResult>,
    pub config: BendConfig,
}

fn bend_note(config: &BendConfig, naming: Naming) -> Option<NoteInfo> {
    let semitones = config.depth_cents / 100.0;
    ((semitones - semitones.round()).abs() < 1e-6 && semitones >= 1.0).then(|| {
        NoteInfo::new(
            config.base.midi() - semitones.round() as i32,
            Spelling::Flats,
            naming,
        )
    })
}

impl BendView {
    fn build(bend: &BendTrainer, cents: Option<f64>, settings: &Settings) -> Self {
        let config = bend.config();
        Self {
            running: bend.running(),
            phase: bend.phase(),
            rep: bend.rep(),
            target: bend.target(),
            cents: cents.filter(|_| bend.running()),
            base: NoteInfo::from_note(config.base, settings.naming),
            bend_note: bend_note(&config, settings.naming),
            results: bend.results().to_vec(),
            config,
        }
    }
}

#[derive(Clone)]
struct Trainers {
    practice: Arc<Mutex<Practice>>,
    drill: Arc<Mutex<DrillState>>,
    bend: Arc<Mutex<BendTrainer>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StepInfo {
    pub note: Option<NoteInfo>,
    pub beats: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DrillStarted {
    pub id: u64,
    pub steps: Vec<StepInfo>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClickConfig {
    pub enabled: bool,
    pub volume: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DrillView {
    pub id: u64,
    pub running: bool,
    pub phase: DrillPhase,
    pub index: usize,
    pub progress: f64,
    pub beat: i64,
    pub beats_per_bar: u32,
    pub round: u32,
    pub rounds: u32,
    pub step_phase: Phase,
    pub current: Option<NoteInfo>,
    pub results: Vec<StepResult>,
    pub summary: DrillSummary,
    pub last_round: Option<DrillSummary>,
}

impl DrillView {
    fn build(state: &DrillState, settings: &Settings) -> Self {
        let d = &state.drill;
        let config = d.config();
        Self {
            id: state.id,
            running: d.running(),
            phase: d.phase(),
            index: d.index(),
            progress: d.progress(),
            beat: d.beat(),
            beats_per_bar: match config.pacing {
                Pacing::Timed { beats_per_bar, .. } => beats_per_bar,
                Pacing::Wait { .. } => 0,
            },
            round: d.round(),
            rounds: config.rounds,
            step_phase: d.step_phase(),
            current: d.current().map(|n| NoteInfo::from_note(n, settings.naming)),
            results: d.results(),
            summary: d.summary(),
            last_round: d.last_round(),
        }
    }
}

pub struct DrillState {
    drill: Drill,
    id: u64,
}

pub fn step_infos(spec: &DrillSpec, naming: Naming) -> Vec<StepInfo> {
    build_steps(spec)
        .into_iter()
        .map(|s| StepInfo {
            note: s.note.map(|n| NoteInfo::from_note(n, naming)),
            beats: s.beats,
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PracticeView {
    pub running: bool,
    pub target: Option<NoteInfo>,
    pub target_concert: Option<NoteInfo>,
    pub phase: Phase,
    pub played: Option<NoteInfo>,
    pub score: Score,
    pub config: PracticeConfig,
}

impl PracticeView {
    fn build(practice: &Practice, settings: &Settings) -> Self {
        let target = practice.target();
        let played = match practice.phase() {
            Phase::WrongNote { played } => {
                Some(NoteInfo::new(played, settings.spelling, settings.naming))
            }
            _ => None,
        };
        Self {
            running: practice.running(),
            target: target.map(|n| NoteInfo::from_note(n, settings.naming)),
            target_concert: target.map(|n| {
                NoteInfo::new(
                    settings.instrument.concert_from_written(n.midi()),
                    settings.spelling,
                    settings.naming,
                )
            }),
            phase: practice.phase(),
            played,
            score: practice.score(),
            config: practice.config(),
        }
    }
}

struct Shared {
    status: Option<AudioStatus>,
    settings: Settings,
    generation: u64,
}

enum Command {
    Open {
        device_id: Option<String>,
        channel: u16,
        reply: Sender<Result<AudioStatus, String>>,
    },
    Metronome {
        click: Option<(f64, u32, f64)>,
        reply: Option<Sender<Result<(), String>>>,
    },
}

pub struct Engine {
    shared: Arc<Mutex<Shared>>,
    practice: Arc<Mutex<Practice>>,
    drill: Arc<Mutex<DrillState>>,
    bend: Arc<Mutex<BendTrainer>>,
    commands: Sender<Command>,
    epoch: Instant,
}

impl Engine {
    pub fn start(app: AppHandle) -> Self {
        let ring = Arc::new(Mutex::new(SampleRing::new(RING_SIZE)));
        let shared = Arc::new(Mutex::new(Shared {
            status: None,
            settings: Settings::default(),
            generation: 0,
        }));
        let (tx, rx) = mpsc::channel();
        let epoch = Instant::now();
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        let practice = Arc::new(Mutex::new(Practice::new(seed)));
        let drill = Arc::new(Mutex::new(DrillState {
            drill: Drill::default(),
            id: 0,
        }));
        let bend = Arc::new(Mutex::new(BendTrainer::default()));

        {
            let ring = ring.clone();
            let shared = shared.clone();
            let app = app.clone();
            thread::Builder::new()
                .name("intone-audio".into())
                .spawn(move || audio_loop(rx, ring, shared, app))
                .expect("spawn audio thread");
        }
        {
            let shared = shared.clone();
            let trainers = Trainers {
                practice: practice.clone(),
                drill: drill.clone(),
                bend: bend.clone(),
            };
            let tx = tx.clone();
            thread::Builder::new()
                .name("intone-analysis".into())
                .spawn(move || analysis_loop(ring, shared, trainers, tx, epoch, app))
                .expect("spawn analysis thread");
        }

        Self {
            shared,
            practice,
            drill,
            bend,
            commands: tx,
            epoch,
        }
    }

    pub fn open(&self, device_id: Option<String>, channel: u16) -> Result<AudioStatus, String> {
        let (reply, rx) = mpsc::channel();
        self.commands
            .send(Command::Open {
                device_id,
                channel,
                reply,
            })
            .map_err(|e| e.to_string())?;
        rx.recv().map_err(|e| e.to_string())?
    }

    pub fn status(&self) -> Option<AudioStatus> {
        self.shared.lock().ok()?.status.clone()
    }

    pub fn settings(&self) -> Settings {
        self.shared.lock().map(|s| s.settings).unwrap_or_default()
    }

    pub fn with_practice<R>(&self, f: impl FnOnce(&mut Practice) -> R) -> Option<R> {
        self.practice.lock().ok().map(|mut p| f(&mut p))
    }

    pub fn play_reference(&self) -> Result<(), String> {
        let settings = self.settings();
        let target = self
            .with_practice(|p| p.target())
            .flatten()
            .ok_or_else(|| "no target note".to_string())?;
        let concert = settings.instrument.concert_from_written(target.midi());
        let freq = midi_to_freq(concert as f64, settings.a4);
        let now = self.epoch.elapsed().as_secs_f64();
        self.with_practice(|p| p.mute_until(now + TONE_SECS + TONE_MUTE_TAIL));
        thread::spawn(move || audio::play_tone(freq, TONE_SECS));
        Ok(())
    }

    pub fn drill_build(&self, spec: &DrillSpec) -> Vec<StepInfo> {
        step_infos(spec, self.settings().naming)
    }

    pub fn drill_start(
        &self,
        spec: DrillSpec,
        config: DrillConfig,
        click: ClickConfig,
    ) -> Result<DrillStarted, String> {
        self.practice.lock().map_err(|e| e.to_string())?.stop();
        self.bend.lock().map_err(|e| e.to_string())?.stop();
        let naming = self.settings().naming;
        let steps = build_steps(&spec);
        let metronome = match config.pacing {
            Pacing::Timed {
                bpm, beats_per_bar, ..
            } if click.enabled => Some((bpm, beats_per_bar, click.volume)),
            _ => None,
        };
        let (reply, rx) = mpsc::channel();
        self.commands
            .send(Command::Metronome {
                click: metronome,
                reply: Some(reply),
            })
            .map_err(|e| e.to_string())?;
        rx.recv().map_err(|e| e.to_string())??;
        let now = self.epoch.elapsed().as_secs_f64();
        let mut state = self.drill.lock().map_err(|e| e.to_string())?;
        state.id += 1;
        state.drill.start(steps, config, now);
        Ok(DrillStarted {
            id: state.id,
            steps: state
                .drill
                .steps()
                .iter()
                .map(|s| StepInfo {
                    note: s.note.map(|n| NoteInfo::from_note(n, naming)),
                    beats: s.beats,
                })
                .collect(),
        })
    }

    pub fn drill_stop(&self) {
        if let Ok(mut state) = self.drill.lock() {
            state.drill.stop();
        }
        let _ = self.commands.send(Command::Metronome {
            click: None,
            reply: None,
        });
    }

    pub fn drill_skip(&self) {
        if let Ok(mut state) = self.drill.lock() {
            state.drill.skip();
        }
    }

    pub fn bend_start(&self, config: BendConfig) -> Result<(), String> {
        self.drill_stop();
        self.practice.lock().map_err(|e| e.to_string())?.stop();
        let now = self.epoch.elapsed().as_secs_f64();
        self.bend
            .lock()
            .map_err(|e| e.to_string())?
            .start(config, now);
        Ok(())
    }

    pub fn bend_stop(&self) {
        if let Ok(mut b) = self.bend.lock() {
            b.stop();
        }
    }

    pub fn bend_skip(&self) {
        let now = self.epoch.elapsed().as_secs_f64();
        if let Ok(mut b) = self.bend.lock() {
            b.skip(now);
        }
    }

    pub fn bend_reference(&self, config: BendConfig) -> Result<(), String> {
        let settings = self.settings();
        let concert = settings.instrument.concert_from_written(config.base.midi());
        let base = midi_to_freq(concert as f64, settings.a4);
        let bent = base * 2f64.powf(-config.depth_cents / 1200.0);
        thread::spawn(move || audio::play_sequence(vec![base, bent, base], BEND_TONE_SECS));
        Ok(())
    }

    pub fn play_notes(&self, written: Vec<i32>, note_secs: f64) -> Result<(), String> {
        let settings = self.settings();
        let freqs = written
            .into_iter()
            .map(|w| {
                midi_to_freq(
                    settings.instrument.concert_from_written(w) as f64,
                    settings.a4,
                )
            })
            .collect();
        let secs = note_secs.clamp(0.15, 3.0);
        thread::spawn(move || audio::play_sequence(freqs, secs));
        Ok(())
    }

    pub fn set_settings(&self, mut settings: Settings) {
        settings.a4 = settings.a4.clamp(400.0, 480.0);
        settings.gate_db = settings.gate_db.clamp(-90.0, 0.0);
        if let Ok(mut s) = self.shared.lock() {
            s.settings = settings;
        }
    }
}

fn audio_loop(
    rx: Receiver<Command>,
    ring: Arc<Mutex<SampleRing>>,
    shared: Arc<Mutex<Shared>>,
    app: AppHandle,
) {
    let mut capture: Option<Capture> = None;
    let mut metronome: Option<cpal::Stream> = None;
    while let Ok(cmd) = rx.recv() {
        match cmd {
            Command::Metronome { click, reply } => {
                metronome.take();
                let result = match click {
                    Some((bpm, beats_per_bar, volume)) => {
                        audio::start_metronome(bpm, beats_per_bar, volume).map(|s| {
                            metronome = Some(s);
                        })
                    }
                    None => Ok(()),
                };
                if let Some(reply) = reply {
                    let _ = reply.send(result);
                }
            }
            Command::Open {
                device_id,
                channel,
                reply,
            } => {
                capture.take();
                if let Ok(mut r) = ring.lock() {
                    r.clear();
                }
                let err_app = app.clone();
                let result =
                    audio::open_input(device_id.as_deref(), channel, ring.clone(), move |e| {
                        let _ = err_app.emit("audio-error", e.to_string());
                    });
                let status = result
                    .as_ref()
                    .map(|c| c.status.clone())
                    .map_err(Clone::clone);
                if let Ok(mut s) = shared.lock() {
                    s.generation += 1;
                    s.status = status.as_ref().ok().cloned();
                }
                capture = result.ok();
                let _ = reply.send(status);
            }
        }
    }
}

fn frame_size(sample_rate: u32) -> usize {
    if sample_rate <= 48_000 { 4096 } else { 8192 }
}

fn analysis_loop(
    ring: Arc<Mutex<SampleRing>>,
    shared: Arc<Mutex<Shared>>,
    trainers: Trainers,
    commands: Sender<Command>,
    epoch: Instant,
    app: AppHandle,
) {
    let Trainers {
        practice,
        drill,
        bend,
    } = trainers;
    let mut drill_was_running = false;
    let mut bend_cents: Option<f64> = None;
    let mut generation = u64::MAX;
    let mut yin: Option<Yin> = None;
    let mut tracker = NoteTracker::default();
    let mut steadiness = Steadiness::new(STEADINESS_FRAMES, STEADINESS_MIN);
    let mut frame: Vec<f32> = Vec::new();

    loop {
        thread::sleep(TICK);
        let (status, settings, current) = match shared.lock() {
            Ok(s) => (s.status.clone(), s.settings, s.generation),
            Err(_) => continue,
        };
        let Some(status) = status else { continue };

        if current != generation {
            generation = current;
            let size = frame_size(status.sample_rate);
            yin = Some(Yin::new(status.sample_rate, size));
            frame = vec![0.0; size];
            tracker.reset();
            steadiness.clear();
        }
        let Some(detector) = yin.as_mut() else {
            continue;
        };

        if let Ok(r) = ring.lock() {
            r.latest(&mut frame);
        }
        let level_db = rms_db(&frame[frame.len() - LEVEL_WINDOW..]);
        let raw = (level_db >= settings.gate_db)
            .then(|| detector.detect(&frame))
            .flatten();
        let pitch = raw.filter(|p| p.clarity >= MIN_CLARITY);

        tracker.update(pitch.map(|p| freq_to_midi(p.frequency, settings.a4)));
        let midi = tracker.stable();
        let cents = tracker.cents();
        steadiness.push(midi.filter(|_| pitch.is_some()), cents);
        let written_midi = midi.map(|m| settings.instrument.written_from_concert(m));

        let practice_view = match practice.lock() {
            Ok(mut p) => {
                p.update(epoch.elapsed().as_secs_f64(), written_midi, cents);
                PracticeView::build(&p, &settings)
            }
            Err(_) => continue,
        };
        let drill_view = match drill.lock() {
            Ok(mut d) => {
                d.drill
                    .update(epoch.elapsed().as_secs_f64(), written_midi, cents);
                DrillView::build(&d, &settings)
            }
            Err(_) => continue,
        };
        if drill_was_running && !drill_view.running {
            let _ = commands.send(Command::Metronome {
                click: None,
                reply: None,
            });
        }
        drill_was_running = drill_view.running;
        let bend_view = match bend.lock() {
            Ok(mut b) => {
                if b.running() {
                    let base = midi_to_freq(
                        settings
                            .instrument
                            .concert_from_written(b.config().base.midi())
                            as f64,
                        settings.a4,
                    );
                    let now_cents = raw
                        .filter(|p| p.clarity >= BEND_CLARITY)
                        .map(|p| cents_from(p.frequency, base))
                        .filter(|c| c.abs() <= 450.0);
                    bend_cents = match (now_cents, bend_cents) {
                        (Some(c), Some(prev)) if (c - prev).abs() < 150.0 => {
                            Some(prev + BEND_SMOOTHING * (c - prev))
                        }
                        (c, _) => c,
                    };
                    b.update(epoch.elapsed().as_secs_f64(), bend_cents);
                } else {
                    bend_cents = None;
                }
                BendView::build(&b, bend_cents, &settings)
            }
            Err(_) => continue,
        };
        let written = written_midi.map(|w| {
            [&practice_view.target, &drill_view.current]
                .into_iter()
                .flatten()
                .find(|t| t.midi == w)
                .cloned()
                .unwrap_or_else(|| NoteInfo::new(w, settings.spelling, settings.naming))
        });

        let _ = app.emit(
            "audio-frame",
            FrameEvent {
                level_db,
                gate_db: settings.gate_db,
                frequency: pitch.map(|p| p.frequency),
                clarity: pitch.map(|p| p.clarity),
                midi,
                cents,
                concert: midi.map(|m| NoteInfo::new(m, settings.spelling, settings.naming)),
                written,
                steadiness: midi.and_then(|m| steadiness.stats(m)),
                practice: practice_view,
                drill: drill_view,
                bend: bend_view,
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_drill_spec_and_config_from_json() {
        let spec: DrillSpec = serde_json::from_str(
            r#"{
                "source": {
                    "kind": "scale",
                    "root": { "letter": 4, "accidental": 0 },
                    "scale": "harmonicMinor",
                    "octave": 4,
                    "octaves": 1,
                    "pattern": { "kind": "intervals", "size": 3, "alternate": true },
                    "direction": "upDown"
                },
                "beatsPerNote": 1,
                "restBeats": 0,
                "seed": 3
            }"#,
        )
        .unwrap();
        assert_eq!(step_infos(&spec, Naming::Letters).len(), 24);

        let config: DrillConfig = serde_json::from_str(
            r#"{
                "pacing": { "kind": "timed", "bpm": 60, "beatsPerBar": 4, "countInBars": 1 },
                "toleranceCents": 15,
                "rounds": 0
            }"#,
        )
        .unwrap();
        assert!(matches!(
            config.pacing,
            Pacing::Timed {
                beats_per_bar: 4,
                ..
            }
        ));

        let custom: DrillSpec = serde_json::from_str(
            r#"{
                "source": { "kind": "custom", "notes": [{ "letter": 4, "accidental": 0, "octave": 4 }] },
                "beatsPerNote": 16,
                "restBeats": 4,
                "seed": 1
            }"#,
        )
        .unwrap();
        assert_eq!(step_infos(&custom, Naming::Letters).len(), 2);
    }

    #[test]
    fn reads_bend_config_and_writes_bend_view() {
        let config: BendConfig = serde_json::from_str(
            r#"{
                "base": { "letter": 1, "accidental": 0, "octave": 5 },
                "kind": "bendReturn",
                "shape": "steps",
                "depthCents": 100,
                "toleranceCents": 15,
                "holdSecs": 1,
                "reps": 5
            }"#,
        )
        .unwrap();
        let mut b = BendTrainer::default();
        b.start(config, 0.0);
        let json =
            serde_json::to_value(BendView::build(&b, Some(-3.0), &Settings::default())).unwrap();
        assert_eq!(json["phase"]["kind"], "anchor");
        assert_eq!(json["bendNote"]["name"], "D♭5");
        assert_eq!(json["config"]["depthCents"], 100.0);
        assert_eq!(json["cents"], -3.0);
    }

    #[test]
    fn writes_drill_view_in_camel_case() {
        let state = DrillState {
            drill: Drill::default(),
            id: 2,
        };
        let json = serde_json::to_value(DrillView::build(&state, &Settings::default())).unwrap();
        assert_eq!(json["phase"], "idle");
        assert_eq!(json["stepPhase"]["kind"], "idle");
        assert!(json.get("beatsPerBar").is_some());
    }
}
