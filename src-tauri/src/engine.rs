use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use intone_core::{
    Instrument, Naming, NoteInfo, NoteTracker, Spelling, Steadiness, SteadinessStats, Yin,
    freq_to_midi, rms_db,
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
    commands: Sender<Command>,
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
            thread::Builder::new()
                .name("intone-analysis".into())
                .spawn(move || analysis_loop(ring, shared, app))
                .expect("spawn analysis thread");
        }

        Self {
            shared,
            commands: tx,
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

fn analysis_loop(ring: Arc<Mutex<SampleRing>>, shared: Arc<Mutex<Shared>>, app: AppHandle) {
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
                written: midi.map(|m| {
                    NoteInfo::new(
                        settings.instrument.written_from_concert(m),
                        settings.spelling,
                        settings.naming,
                    )
                }),
                steadiness: midi.and_then(|m| steadiness.stats(m)),
            },
        );
    }
}
