use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use intone_core::{
    Instrument, Naming, NoteInfo, NoteTracker, Phase, Practice, PracticeConfig, Score, Spelling,
    Steadiness, SteadinessStats, Yin, freq_to_midi, midi_to_freq, rms_db,
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

use crate::audio::{self, AudioStatus, Capture, SampleRing};

const TICK: Duration = Duration::from_millis(25);
const RING_SIZE: usize = 16384;
const LEVEL_WINDOW: usize = 2048;
const MIN_CLARITY: f64 = 0.8;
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
}

pub struct Engine {
    shared: Arc<Mutex<Shared>>,
    practice: Arc<Mutex<Practice>>,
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
            let practice = practice.clone();
            thread::Builder::new()
                .name("intone-analysis".into())
                .spawn(move || analysis_loop(ring, shared, practice, epoch, app))
                .expect("spawn analysis thread");
        }

        Self {
            shared,
            practice,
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
    while let Ok(cmd) = rx.recv() {
        match cmd {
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
    practice: Arc<Mutex<Practice>>,
    epoch: Instant,
    app: AppHandle,
) {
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
        let pitch = (level_db >= settings.gate_db)
            .then(|| detector.detect(&frame))
            .flatten()
            .filter(|p| p.clarity >= MIN_CLARITY);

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
        let written = written_midi.map(|w| match &practice_view.target {
            Some(t) if t.midi == w => t.clone(),
            _ => NoteInfo::new(w, settings.spelling, settings.naming),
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
            },
        );
    }
}
