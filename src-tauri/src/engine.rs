use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use intone_core::{NoteTracker, Yin, freq_to_midi, rms_db};
use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::audio::{self, AudioStatus, Capture, SampleRing};

const TICK: Duration = Duration::from_millis(25);
const RING_SIZE: usize = 16384;
const LEVEL_WINDOW: usize = 2048;
const MIN_CLARITY: f64 = 0.8;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameEvent {
    pub level_db: f64,
    pub gate_db: f64,
    pub frequency: Option<f64>,
    pub clarity: Option<f64>,
    pub midi: Option<i32>,
    pub cents: Option<f64>,
}

struct Shared {
    status: Option<AudioStatus>,
    gate_db: f64,
    a4: f64,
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
            gate_db: -50.0,
            a4: 440.0,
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

    pub fn set_gate(&self, db: f64) {
        if let Ok(mut s) = self.shared.lock() {
            s.gate_db = db.clamp(-90.0, 0.0);
        }
    }

    pub fn set_a4(&self, hz: f64) {
        if let Ok(mut s) = self.shared.lock() {
            s.a4 = hz.clamp(400.0, 480.0);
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
    let mut frame: Vec<f32> = Vec::new();

    loop {
        thread::sleep(TICK);
        let (status, gate_db, a4, current) = match shared.lock() {
            Ok(s) => (s.status.clone(), s.gate_db, s.a4, s.generation),
            Err(_) => continue,
        };
        let Some(status) = status else { continue };

        if current != generation {
            generation = current;
            let size = frame_size(status.sample_rate);
            yin = Some(Yin::new(status.sample_rate, size));
            frame = vec![0.0; size];
            tracker.reset();
        }
        let Some(detector) = yin.as_mut() else {
            continue;
        };

        if let Ok(r) = ring.lock() {
            r.latest(&mut frame);
        }
        let level_db = rms_db(&frame[frame.len() - LEVEL_WINDOW..]);
        let pitch = (level_db >= gate_db)
            .then(|| detector.detect(&frame))
            .flatten()
            .filter(|p| p.clarity >= MIN_CLARITY);

        tracker.update(pitch.map(|p| freq_to_midi(p.frequency, a4)));

        let _ = app.emit(
            "audio-frame",
            FrameEvent {
                level_db,
                gate_db,
                frequency: pitch.map(|p| p.frequency),
                clarity: pitch.map(|p| p.clarity),
                midi: tracker.stable(),
                cents: tracker.cents(),
            },
        );
    }
}
