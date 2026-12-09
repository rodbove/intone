#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::music::{Note, Spelling, is_natural};
use crate::practice::{Phase, TargetSpelling};
use crate::scales::{Direction, Pattern, PitchClass, ScaleKind, exercise, scale_notes, xorshift};

const WRONG_NOTE_DELAY: f64 = 0.35;
const LATENCY: f64 = 0.08;
const GRACE: f64 = 0.1;
const HIT_RATIO: f64 = 0.4;

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "camelCase"))]
pub enum NoteSource {
    Random {
        low: i32,
        high: i32,
        count: u32,
        accidentals: bool,
        spelling: TargetSpelling,
    },
    #[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
    Scale {
        root: PitchClass,
        scale: ScaleKind,
        octave: i8,
        octaves: u8,
        pattern: Pattern,
        direction: Direction,
    },
    Custom {
        notes: Vec<Note>,
    },
}

#[derive(Debug, Clone, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct DrillSpec {
    pub source: NoteSource,
    pub beats_per_note: f64,
    pub rest_beats: f64,
    pub seed: u64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct Step {
    pub note: Option<Note>,
    pub beats: f64,
}

fn random_notes(
    low: i32,
    high: i32,
    count: u32,
    accidentals: bool,
    spelling: TargetSpelling,
    seed: u64,
) -> Vec<Note> {
    let (low, high) = (low.min(high), low.max(high));
    let mut pool: Vec<i32> = (low..=high)
        .filter(|&m| accidentals || is_natural(m))
        .collect();
    if pool.is_empty() {
        pool.push(low);
    }
    let mut rng = seed.wrapping_mul(0x2545_F491_4F6C_DD1D) | 1;
    let mut out: Vec<Note> = Vec::with_capacity(count as usize);
    for _ in 0..count.max(1) {
        let choices: Vec<i32> = match out.last() {
            Some(prev) if pool.len() > 1 => {
                pool.iter().copied().filter(|&m| m != prev.midi()).collect()
            }
            _ => pool.clone(),
        };
        let midi = choices[(xorshift(&mut rng) % choices.len() as u64) as usize];
        let sharp = match spelling {
            TargetSpelling::Sharps => true,
            TargetSpelling::Flats => false,
            TargetSpelling::Mixed => xorshift(&mut rng) & 1 == 0,
        };
        let spelling = if sharp {
            Spelling::Sharps
        } else {
            Spelling::Flats
        };
        out.push(Note::from_midi(midi, spelling));
    }
    out
}

pub fn build_notes(source: &NoteSource, seed: u64) -> Vec<Note> {
    match source {
        NoteSource::Random {
            low,
            high,
            count,
            accidentals,
            spelling,
        } => random_notes(*low, *high, *count, *accidentals, *spelling, seed),
        NoteSource::Scale {
            root,
            scale,
            octave,
            octaves,
            pattern,
            direction,
        } => exercise(
            &scale_notes(*root, *scale, *octave, *octaves),
            *pattern,
            *direction,
            seed,
        ),
        NoteSource::Custom { notes } => notes.clone(),
    }
}

pub fn build_steps(spec: &DrillSpec) -> Vec<Step> {
    let beats = spec.beats_per_note.max(0.125);
    let mut steps = Vec::new();
    for note in build_notes(&spec.source, spec.seed) {
        if spec.rest_beats > 0.0 && !steps.is_empty() {
            steps.push(Step {
                note: None,
                beats: spec.rest_beats,
            });
        }
        steps.push(Step {
            note: Some(note),
            beats,
        });
    }
    steps
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase"
    )
)]
pub enum Pacing {
    Wait {
        hold_secs: f64,
    },
    Timed {
        bpm: f64,
        beats_per_bar: u32,
        count_in_bars: u32,
    },
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct DrillConfig {
    pub pacing: Pacing,
    pub tolerance_cents: f64,
    pub rounds: u32,
    #[cfg_attr(feature = "serde", serde(default))]
    pub round_rest_beats: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum StepStatus {
    #[default]
    Pending,
    Active,
    Hit,
    Miss,
    Rest,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct StepStats {
    pub status: StepStatus,
    pub first_try: bool,
    frames: u32,
    on_note: u32,
    in_tune: u32,
    cents_sum: f64,
    cents_sq: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct StepResult {
    pub status: StepStatus,
    pub first_try: bool,
    pub on_note: f64,
    pub in_tune: f64,
    pub mean_cents: Option<f64>,
    pub spread_cents: Option<f64>,
}

impl StepStats {
    fn result(&self) -> StepResult {
        let ratio = |n: u32| {
            if self.frames == 0 {
                0.0
            } else {
                n as f64 / self.frames as f64
            }
        };
        let mean = (self.on_note > 0).then(|| self.cents_sum / self.on_note as f64);
        let spread = mean.map(|m| {
            (self.cents_sq / self.on_note as f64 - m * m)
                .max(0.0)
                .sqrt()
        });
        StepResult {
            status: self.status,
            first_try: self.first_try,
            on_note: ratio(self.on_note),
            in_tune: ratio(self.in_tune),
            mean_cents: mean,
            spread_cents: spread,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum DrillPhase {
    Idle,
    CountIn,
    Playing,
    Break,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct DrillSummary {
    pub hits: u32,
    pub misses: u32,
    pub first_try: u32,
    pub in_tune: f64,
}

pub struct Drill {
    steps: Vec<Step>,
    starts: Vec<f64>,
    total_beats: f64,
    config: DrillConfig,
    stats: Vec<StepStats>,
    phase: DrillPhase,
    start: f64,
    index: usize,
    round: u32,
    beat: i64,
    progress: f64,
    step_phase: Phase,
    hold_start: Option<f64>,
    wrong_start: Option<f64>,
    need_release: bool,
    break_start: Option<f64>,
    last_round: Option<DrillSummary>,
}

impl Default for Drill {
    fn default() -> Self {
        Self {
            steps: Vec::new(),
            starts: Vec::new(),
            total_beats: 0.0,
            config: DrillConfig {
                pacing: Pacing::Wait { hold_secs: 0.3 },
                tolerance_cents: 20.0,
                rounds: 1,
                round_rest_beats: 0.0,
            },
            stats: Vec::new(),
            phase: DrillPhase::Idle,
            start: 0.0,
            index: 0,
            round: 0,
            beat: 0,
            progress: 0.0,
            step_phase: Phase::Idle,
            hold_start: None,
            wrong_start: None,
            need_release: false,
            break_start: None,
            last_round: None,
        }
    }
}

impl Drill {
    pub fn start(&mut self, steps: Vec<Step>, config: DrillConfig, now: f64) {
        let steps: Vec<Step> = match config.pacing {
            Pacing::Wait { .. } => steps.into_iter().filter(|s| s.note.is_some()).collect(),
            Pacing::Timed { .. } => steps,
        };
        let mut acc = 0.0;
        self.starts = steps
            .iter()
            .map(|s| {
                let at = acc;
                acc += s.beats;
                at
            })
            .collect();
        self.total_beats = acc;
        self.steps = steps;
        self.config = config;
        self.start = now;
        self.round = 0;
        self.last_round = None;
        self.reset_round();
        self.phase = if self.steps.is_empty() {
            DrillPhase::Finished
        } else {
            match config.pacing {
                Pacing::Timed { count_in_bars, .. } if count_in_bars > 0 => DrillPhase::CountIn,
                _ => DrillPhase::Playing,
            }
        };
        if self.phase == DrillPhase::Playing {
            self.activate(0);
        }
    }

    pub fn stop(&mut self) {
        self.phase = DrillPhase::Idle;
        self.step_phase = Phase::Idle;
    }

    pub fn skip(&mut self) {
        if self.phase != DrillPhase::Playing || !matches!(self.config.pacing, Pacing::Wait { .. }) {
            return;
        }
        self.stats[self.index].status = StepStatus::Miss;
        self.advance_wait();
    }

    pub fn running(&self) -> bool {
        matches!(
            self.phase,
            DrillPhase::CountIn | DrillPhase::Playing | DrillPhase::Break
        )
    }

    pub fn phase(&self) -> DrillPhase {
        self.phase
    }

    pub fn steps(&self) -> &[Step] {
        &self.steps
    }

    pub fn config(&self) -> DrillConfig {
        self.config
    }

    pub fn index(&self) -> usize {
        self.index
    }

    pub fn round(&self) -> u32 {
        self.round
    }

    pub fn beat(&self) -> i64 {
        self.beat
    }

    pub fn progress(&self) -> f64 {
        self.progress
    }

    pub fn step_phase(&self) -> Phase {
        self.step_phase
    }

    pub fn current(&self) -> Option<Note> {
        matches!(self.phase, DrillPhase::CountIn | DrillPhase::Playing)
            .then(|| self.steps.get(self.index).and_then(|s| s.note))
            .flatten()
    }

    pub fn results(&self) -> Vec<StepResult> {
        self.stats.iter().map(StepStats::result).collect()
    }

    pub fn last_round(&self) -> Option<DrillSummary> {
        self.last_round
    }

    pub fn summary(&self) -> DrillSummary {
        let mut s = DrillSummary::default();
        let (mut tune, mut frames) = (0u32, 0u32);
        for st in &self.stats {
            match st.status {
                StepStatus::Hit => s.hits += 1,
                StepStatus::Miss => s.misses += 1,
                _ => {}
            }
            if st.status == StepStatus::Hit && st.first_try {
                s.first_try += 1;
            }
            tune += st.in_tune;
            frames += st.frames;
        }
        s.in_tune = if frames == 0 {
            0.0
        } else {
            tune as f64 / frames as f64
        };
        s
    }

    fn reset_round(&mut self) {
        self.stats = self
            .steps
            .iter()
            .map(|s| StepStats {
                status: if s.note.is_some() {
                    StepStatus::Pending
                } else {
                    StepStatus::Rest
                },
                first_try: true,
                ..StepStats::default()
            })
            .collect();
        self.index = 0;
        self.progress = 0.0;
        self.hold_start = None;
        self.wrong_start = None;
        self.need_release = false;
        self.step_phase = Phase::Listening;
    }

    fn activate(&mut self, index: usize) {
        self.index = index;
        self.progress = 0.0;
        self.hold_start = None;
        self.wrong_start = None;
        if let Some(st) = self.stats.get_mut(index)
            && st.status == StepStatus::Pending
        {
            st.status = StepStatus::Active;
        }
    }

    fn last_round_running(&self) -> bool {
        self.config.rounds > 0 && self.round + 1 >= self.config.rounds
    }

    fn end_round(&mut self) -> bool {
        self.last_round = Some(self.summary());
        let more = !self.last_round_running();
        self.round += 1;
        if !more {
            self.phase = DrillPhase::Finished;
            self.step_phase = Phase::Idle;
        }
        more
    }

    fn begin_round(&mut self) {
        self.reset_round();
        self.activate(0);
        self.phase = DrillPhase::Playing;
    }

    fn finish_round_steps(&mut self) {
        for i in self.index..self.steps.len() {
            self.finish_step(i);
        }
    }

    pub fn update(&mut self, now: f64, written: Option<i32>, cents: Option<f64>) {
        if !self.running() {
            return;
        }
        match self.config.pacing {
            Pacing::Timed {
                bpm,
                beats_per_bar,
                count_in_bars,
            } => self.update_timed(now, written, cents, bpm, beats_per_bar, count_in_bars),
            Pacing::Wait { hold_secs } => {
                if self.phase == DrillPhase::Break {
                    self.update_break(now);
                } else {
                    self.update_wait(now, written, cents, hold_secs);
                }
            }
        }
    }

    fn update_break(&mut self, now: f64) {
        let rest = self.config.round_rest_beats.max(0.0);
        let begun = *self.break_start.get_or_insert(now);
        self.progress = if rest > 0.0 {
            ((now - begun) / rest).min(1.0)
        } else {
            1.0
        };
        if self.progress >= 1.0 {
            self.break_start = None;
            self.begin_round();
            self.step_phase = Phase::Listening;
        }
    }

    fn update_timed(
        &mut self,
        now: f64,
        written: Option<i32>,
        cents: Option<f64>,
        bpm: f64,
        beats_per_bar: u32,
        count_in_bars: u32,
    ) {
        let beat_len = 60.0 / bpm.max(1.0);
        let count_in = (count_in_bars * beats_per_bar) as f64;
        let elapsed = (now - self.start) / beat_len;
        self.beat = elapsed.floor() as i64;
        let t = elapsed - count_in - LATENCY / beat_len;
        if t < 0.0 {
            if elapsed >= count_in {
                self.phase = DrillPhase::Playing;
            }
            return;
        }
        self.phase = DrillPhase::Playing;
        let rest = self.config.round_rest_beats.max(0.0);
        let cycle = self.total_beats + rest;
        let round = (t / cycle).floor() as u32;
        while self.round < round && self.running() {
            self.finish_round_steps();
            if self.end_round() {
                self.begin_round();
            }
        }
        if !self.running() {
            return;
        }
        let pos = t - round as f64 * cycle;
        if pos >= self.total_beats {
            self.finish_round_steps();
            if self.last_round_running() {
                self.end_round();
                return;
            }
            self.phase = DrillPhase::Break;
            self.step_phase = Phase::Listening;
            self.progress = ((pos - self.total_beats) / rest).clamp(0.0, 1.0);
            return;
        }
        let idx = self.starts.partition_point(|&s| s <= pos).saturating_sub(1);
        if idx != self.index {
            for i in self.index..idx {
                self.finish_step(i);
            }
            self.activate(idx);
        }
        let step = self.steps[idx];
        let into = pos - self.starts[idx];
        self.progress = (into / step.beats).clamp(0.0, 1.0);
        let Some(target) = step.note else {
            self.step_phase = Phase::Listening;
            return;
        };
        let grace = (GRACE / beat_len).min(step.beats * 0.3);
        let tolerance = self.config.tolerance_cents;
        let st = &mut self.stats[idx];
        let on_note = written == Some(target.midi());
        let c = cents.unwrap_or(0.0);
        if into >= grace {
            st.frames += 1;
            if on_note {
                st.on_note += 1;
                st.cents_sum += c;
                st.cents_sq += c * c;
                if c.abs() <= tolerance {
                    st.in_tune += 1;
                }
            }
        }
        self.step_phase = match written {
            None => Phase::Listening,
            Some(w) if !on_note => Phase::WrongNote { played: w },
            Some(_) if c.abs() > tolerance => Phase::OutOfTune { cents: c },
            Some(_) => Phase::Holding {
                progress: self.progress,
            },
        };
    }

    fn finish_step(&mut self, i: usize) {
        let Some(st) = self.stats.get_mut(i) else {
            return;
        };
        if matches!(st.status, StepStatus::Active | StepStatus::Pending) {
            let ratio = if st.frames == 0 {
                0.0
            } else {
                st.on_note as f64 / st.frames as f64
            };
            st.status = if ratio >= HIT_RATIO {
                StepStatus::Hit
            } else {
                StepStatus::Miss
            };
        }
    }

    fn update_wait(&mut self, now: f64, written: Option<i32>, cents: Option<f64>, hold: f64) {
        let Some(target) = self.steps.get(self.index).and_then(|s| s.note) else {
            return;
        };
        let target = target.midi();
        let previous = self
            .index
            .checked_sub(1)
            .and_then(|i| self.steps[i].note)
            .map(|n| n.midi());

        if self.need_release {
            if written == Some(target) {
                self.step_phase = Phase::Listening;
                return;
            }
            self.need_release = false;
        }

        let (Some(played), Some(c)) = (written, cents) else {
            self.hold_start = None;
            self.wrong_start = None;
            self.step_phase = Phase::Listening;
            return;
        };
        let st = &mut self.stats[self.index];
        st.frames += 1;

        if played != target {
            self.hold_start = None;
            if Some(played) == previous && st.on_note == 0 {
                self.step_phase = Phase::Listening;
                return;
            }
            let since = *self.wrong_start.get_or_insert(now);
            if now - since >= WRONG_NOTE_DELAY {
                st.first_try = false;
                self.step_phase = Phase::WrongNote { played };
            }
            return;
        }

        self.wrong_start = None;
        st.on_note += 1;
        st.cents_sum += c;
        st.cents_sq += c * c;
        if c.abs() > self.config.tolerance_cents {
            self.hold_start = None;
            self.step_phase = Phase::OutOfTune { cents: c };
            return;
        }
        st.in_tune += 1;
        let begun = *self.hold_start.get_or_insert(now);
        let progress = ((now - begun) / hold.max(0.05)).min(1.0);
        self.progress = progress;
        self.step_phase = Phase::Holding { progress };
        if progress >= 1.0 {
            self.stats[self.index].status = StepStatus::Hit;
            self.advance_wait();
        }
    }

    fn advance_wait(&mut self) {
        let current = self.steps[self.index].note.map(|n| n.midi());
        let next = self.index + 1;
        if next >= self.steps.len() {
            if !self.end_round() {
                return;
            }
            if self.config.round_rest_beats > 0.0 {
                self.phase = DrillPhase::Break;
                self.break_start = None;
                self.progress = 0.0;
                self.step_phase = Phase::Listening;
                return;
            }
            self.begin_round();
            self.need_release =
                self.steps.first().and_then(|s| s.note).map(|n| n.midi()) == current;
            return;
        }
        self.activate(next);
        self.need_release = self.steps[next].note.map(|n| n.midi()) == current;
        self.step_phase = Phase::Listening;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f64 = 0.025;

    fn notes(midis: &[i32]) -> Vec<Step> {
        midis
            .iter()
            .map(|&m| Step {
                note: Some(Note::from_midi(m, Spelling::Flats)),
                beats: 1.0,
            })
            .collect()
    }

    fn timed(bpm: f64, count_in_bars: u32, rounds: u32) -> DrillConfig {
        DrillConfig {
            pacing: Pacing::Timed {
                bpm,
                beats_per_bar: 4,
                count_in_bars,
            },
            tolerance_cents: 15.0,
            rounds,
            round_rest_beats: 0.0,
        }
    }

    fn wait(rounds: u32) -> DrillConfig {
        DrillConfig {
            pacing: Pacing::Wait { hold_secs: 0.2 },
            tolerance_cents: 15.0,
            rounds,
            round_rest_beats: 0.0,
        }
    }

    fn play(d: &mut Drill, t: &mut f64, secs: f64, written: Option<i32>, cents: f64) {
        let end = *t + secs;
        while *t < end - 1e-9 {
            d.update(*t, written, written.map(|_| cents));
            *t += TICK;
        }
    }

    mod building {
        use super::*;

        #[test]
        fn inserts_rests_between_notes() {
            let spec = DrillSpec {
                source: NoteSource::Custom {
                    notes: vec![
                        Note::from_midi(67, Spelling::Sharps),
                        Note::from_midi(71, Spelling::Sharps),
                    ],
                },
                beats_per_note: 16.0,
                rest_beats: 2.0,
                seed: 1,
            };
            let steps = build_steps(&spec);
            assert_eq!(steps.len(), 3);
            assert_eq!(steps[0].beats, 16.0);
            assert_eq!(steps[1].note, None);
            assert_eq!(steps[1].beats, 2.0);
            assert!(steps[2].note.is_some());
        }

        #[test]
        fn builds_random_notes_in_range_without_repeats() {
            let source = NoteSource::Random {
                low: 60,
                high: 64,
                count: 50,
                accidentals: false,
                spelling: TargetSpelling::Flats,
            };
            let ns = build_notes(&source, 9);
            assert_eq!(ns.len(), 50);
            assert!(
                ns.iter()
                    .all(|n| (60..=64).contains(&n.midi()) && n.accidental == 0)
            );
            assert!(ns.windows(2).all(|w| w[0] != w[1]));
            assert_eq!(ns, build_notes(&source, 9));
        }

        #[test]
        fn builds_scale_exercises() {
            let source = NoteSource::Scale {
                root: PitchClass::new(4, 0),
                scale: ScaleKind::Major,
                octave: 4,
                octaves: 1,
                pattern: Pattern::Straight,
                direction: Direction::Up,
            };
            let ns = build_notes(&source, 0);
            assert_eq!(ns.len(), 8);
            assert_eq!(ns[6].name(crate::music::Naming::Letters), "F♯5");
        }
    }

    mod when_timed {
        use super::*;

        #[test]
        fn counts_in_before_playing() {
            let mut d = Drill::default();
            d.start(notes(&[67, 71]), timed(120.0, 1, 1), 0.0);
            let mut t = 0.0;
            play(&mut d, &mut t, 1.9, None, 0.0);
            assert_eq!(d.phase(), DrillPhase::CountIn);
            assert_eq!(d.beat(), 3);
            play(&mut d, &mut t, 0.2, None, 0.0);
            assert_eq!(d.phase(), DrillPhase::Playing);
        }

        #[test]
        fn moves_through_steps_on_the_beat() {
            let mut d = Drill::default();
            d.start(notes(&[67, 71, 74]), timed(60.0, 0, 1), 0.0);
            let mut t = 0.0;
            play(&mut d, &mut t, 0.5, Some(67), 0.0);
            assert_eq!(d.index(), 0);
            play(&mut d, &mut t, 1.0, Some(71), 0.0);
            assert_eq!(d.index(), 1);
            assert_eq!(d.current().map(|n| n.midi()), Some(71));
        }

        #[test]
        fn marks_steps_hit_or_missed() {
            let mut d = Drill::default();
            d.start(notes(&[67, 71, 74]), timed(60.0, 0, 1), 0.0);
            let mut t = 0.0;
            play(&mut d, &mut t, 1.0, Some(67), 2.0);
            play(&mut d, &mut t, 1.0, Some(72), 0.0);
            play(&mut d, &mut t, 1.2, Some(74), 30.0);
            let r = d.results();
            assert_eq!(r[0].status, StepStatus::Hit);
            assert_eq!(r[1].status, StepStatus::Miss);
            assert_eq!(r[2].status, StepStatus::Hit);
            assert!(r[0].in_tune > 0.8);
            assert_eq!(r[2].in_tune, 0.0);
            assert!((r[2].mean_cents.unwrap() - 30.0).abs() < 1e-9);
            assert_eq!(d.phase(), DrillPhase::Finished);
        }

        #[test]
        fn repeats_rounds_until_the_limit() {
            let mut d = Drill::default();
            d.start(notes(&[67, 71]), timed(120.0, 0, 3), 0.0);
            let mut t = 0.0;
            play(&mut d, &mut t, 1.2, Some(67), 0.0);
            assert_eq!(d.round(), 1);
            assert!(d.running());
            assert_eq!(
                d.last_round().unwrap().hits + d.last_round().unwrap().misses,
                2
            );
            play(&mut d, &mut t, 2.0, Some(67), 0.0);
            assert_eq!(d.phase(), DrillPhase::Finished);
        }

        #[test]
        fn loops_forever_with_zero_rounds() {
            let mut d = Drill::default();
            d.start(notes(&[67]), timed(240.0, 0, 0), 0.0);
            let mut t = 0.0;
            play(&mut d, &mut t, 5.0, Some(67), 0.0);
            assert!(d.running());
            assert!(d.round() > 10);
        }

        #[test]
        fn skips_rests_when_scoring() {
            let mut d = Drill::default();
            let steps = vec![
                Step {
                    note: Some(Note::from_midi(67, Spelling::Flats)),
                    beats: 1.0,
                },
                Step {
                    note: None,
                    beats: 1.0,
                },
            ];
            d.start(steps, timed(60.0, 0, 1), 0.0);
            let mut t = 0.0;
            play(&mut d, &mut t, 2.2, Some(67), 0.0);
            assert_eq!(d.results()[1].status, StepStatus::Rest);
            assert_eq!(d.summary().hits, 1);
            assert_eq!(d.summary().misses, 0);
        }

        mod with_a_rest_between_rounds {
            use super::*;

            fn drill(rounds: u32) -> Drill {
                let mut d = Drill::default();
                let config = DrillConfig {
                    round_rest_beats: 2.0,
                    ..timed(60.0, 0, rounds)
                };
                d.start(notes(&[67, 71]), config, 0.0);
                d
            }

            #[test]
            fn breaks_after_the_last_note() {
                let mut d = drill(3);
                let mut t = 0.0;
                play(&mut d, &mut t, 2.5, Some(67), 0.0);
                assert_eq!(d.phase(), DrillPhase::Break);
                assert_eq!(d.round(), 0);
                assert_eq!(d.current(), None);
                assert_eq!(d.results()[0].status, StepStatus::Hit);
                assert_eq!(d.results()[1].status, StepStatus::Miss);
            }

            #[test]
            fn starts_the_next_round_after_the_rest() {
                let mut d = drill(3);
                let mut t = 0.0;
                play(&mut d, &mut t, 4.3, Some(67), 0.0);
                assert_eq!(d.phase(), DrillPhase::Playing);
                assert_eq!(d.round(), 1);
                assert_eq!(d.index(), 0);
            }

            #[test]
            fn finishes_without_a_rest_after_the_last_round() {
                let mut d = drill(1);
                let mut t = 0.0;
                play(&mut d, &mut t, 2.3, Some(67), 0.0);
                assert_eq!(d.phase(), DrillPhase::Finished);
            }
        }
    }

    mod when_waiting {
        use super::*;

        #[test]
        fn advances_after_the_hold_time() {
            let mut d = Drill::default();
            d.start(notes(&[67, 71]), wait(1), 0.0);
            let mut t = 0.0;
            play(&mut d, &mut t, 0.1, Some(67), 0.0);
            assert_eq!(d.index(), 0);
            play(&mut d, &mut t, 0.2, Some(67), 0.0);
            assert_eq!(d.index(), 1);
            assert_eq!(d.results()[0].status, StepStatus::Hit);
            assert!(d.results()[0].first_try);
        }

        #[test]
        fn ignores_the_previous_note_still_sounding() {
            let mut d = Drill::default();
            d.start(notes(&[67, 71]), wait(1), 0.0);
            let mut t = 0.0;
            play(&mut d, &mut t, 0.3, Some(67), 0.0);
            play(&mut d, &mut t, 1.0, Some(67), 0.0);
            assert_eq!(d.step_phase(), Phase::Listening);
            play(&mut d, &mut t, 0.3, Some(71), 0.0);
            assert!(d.results()[1].first_try);
            assert_eq!(d.phase(), DrillPhase::Finished);
        }

        #[test]
        fn loses_first_try_after_a_wrong_note() {
            let mut d = Drill::default();
            d.start(notes(&[67]), wait(1), 0.0);
            let mut t = 0.0;
            play(&mut d, &mut t, 0.5, Some(69), 0.0);
            assert_eq!(d.step_phase(), Phase::WrongNote { played: 69 });
            play(&mut d, &mut t, 0.3, Some(67), 0.0);
            let r = d.results()[0];
            assert_eq!(r.status, StepStatus::Hit);
            assert!(!r.first_try);
        }

        #[test]
        fn needs_a_new_attack_for_a_repeated_note() {
            let mut d = Drill::default();
            d.start(notes(&[67, 67]), wait(1), 0.0);
            let mut t = 0.0;
            play(&mut d, &mut t, 1.0, Some(67), 0.0);
            assert_eq!(d.index(), 1);
            play(&mut d, &mut t, 0.1, None, 0.0);
            play(&mut d, &mut t, 0.3, Some(67), 0.0);
            assert_eq!(d.phase(), DrillPhase::Finished);
        }

        #[test]
        fn skips_a_note_as_missed() {
            let mut d = Drill::default();
            d.start(notes(&[67, 71]), wait(1), 0.0);
            d.skip();
            assert_eq!(d.index(), 1);
            assert_eq!(d.results()[0].status, StepStatus::Miss);
        }

        #[test]
        fn drops_rests() {
            let mut d = Drill::default();
            let mut steps = notes(&[67]);
            steps.push(Step {
                note: None,
                beats: 2.0,
            });
            d.start(steps, wait(1), 0.0);
            assert_eq!(d.steps().len(), 1);
        }

        mod with_a_rest_between_rounds {
            use super::*;

            #[test]
            fn waits_before_the_next_round() {
                let mut d = Drill::default();
                let config = DrillConfig {
                    round_rest_beats: 1.0,
                    ..wait(2)
                };
                d.start(notes(&[67]), config, 0.0);
                let mut t = 0.0;
                play(&mut d, &mut t, 0.3, Some(67), 0.0);
                assert_eq!(d.phase(), DrillPhase::Break);
                assert_eq!(d.round(), 1);
                assert_eq!(d.results()[0].status, StepStatus::Hit);
                play(&mut d, &mut t, 0.5, Some(67), 0.0);
                assert_eq!(d.phase(), DrillPhase::Break);
                play(&mut d, &mut t, 0.6, None, 0.0);
                assert_eq!(d.phase(), DrillPhase::Playing);
                assert_eq!(d.results()[0].status, StepStatus::Active);
            }
        }
    }
}
