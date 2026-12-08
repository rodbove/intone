pub mod bend;
pub mod drill;
pub mod music;
pub mod pitch;
pub mod practice;
pub mod scales;
pub mod steadiness;
pub mod tracker;

pub use bend::{BendConfig, BendKind, BendPhase, BendTrainer, CurveShape, RepResult, cents_from};
pub use drill::{
    Drill, DrillConfig, DrillPhase, DrillSpec, DrillSummary, NoteSource, Pacing, Step, StepResult,
    StepStatus, build_notes, build_steps,
};
pub use music::{
    Instrument, Naming, Note, NoteInfo, Spelling, freq_to_midi, is_natural, midi_to_freq,
};
pub use pitch::{Pitch, Yin, rms_db};
pub use practice::{Phase, Practice, PracticeConfig, Score, TargetSpelling};
pub use scales::{
    Direction, Pattern, PitchClass, ScaleKind, exercise, key_signature, scale_degrees, scale_notes,
    signature_accidental,
};
pub use steadiness::{Steadiness, SteadinessStats};
pub use tracker::NoteTracker;
