#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::music::Note;

const ANCHOR_SECS: f64 = 0.5;
const RETURN_SECS: f64 = 0.3;
const REST_SECS: f64 = 1.0;
const MAX_CENTS: f64 = 450.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum BendKind {
    BendReturn,
    Hold,
    Follow,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum CurveShape {
    Ramp,
    Wave,
    Steps,
}

impl CurveShape {
    pub fn duration(&self) -> f64 {
        match self {
            CurveShape::Ramp => 6.0,
            CurveShape::Wave => 8.0,
            CurveShape::Steps => 9.0,
        }
    }

    pub fn target(&self, t: f64, depth: f64) -> f64 {
        let t = t.clamp(0.0, self.duration());
        match self {
            CurveShape::Ramp => {
                let fraction = if t < 1.0 {
                    0.0
                } else if t < 3.0 {
                    (t - 1.0) / 2.0
                } else if t < 4.0 {
                    1.0
                } else {
                    1.0 - (t - 4.0) / 2.0
                };
                -depth * fraction
            }
            CurveShape::Wave => {
                let phase = if t < 1.0 { 0.0 } else { (t - 1.0) / 3.0 };
                let fraction = (1.0 - (std::f64::consts::TAU * phase).cos()) / 2.0;
                let fraction = if t >= 7.0 { 0.0 } else { fraction };
                -depth * fraction
            }
            CurveShape::Steps => {
                const LEVELS: [f64; 9] = [0.0, 0.25, 0.5, 0.75, 1.0, 0.75, 0.5, 0.25, 0.0];
                let i = (t as usize).min(LEVELS.len() - 1);
                -depth * LEVELS[i]
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct BendConfig {
    pub base: Note,
    pub kind: BendKind,
    pub shape: CurveShape,
    pub depth_cents: f64,
    pub tolerance_cents: f64,
    pub hold_secs: f64,
    pub reps: u32,
}

impl Default for BendConfig {
    fn default() -> Self {
        Self {
            base: Note {
                letter: 1,
                accidental: 0,
                octave: 5,
            },
            kind: BendKind::BendReturn,
            shape: CurveShape::Ramp,
            depth_cents: 50.0,
            tolerance_cents: 15.0,
            hold_secs: 1.0,
            reps: 5,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(
    feature = "serde",
    serde(
        tag = "kind",
        rename_all = "camelCase",
        rename_all_fields = "camelCase"
    )
)]
pub enum BendPhase {
    Idle,
    Anchor { progress: f64 },
    Bend { progress: f64 },
    Return { progress: f64 },
    Sustain { progress: f64 },
    Follow { progress: f64 },
    Rest,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct RepResult {
    pub complete: bool,
    pub reach_secs: Option<f64>,
    pub return_secs: Option<f64>,
    pub mean_cents: Option<f64>,
    pub spread_cents: Option<f64>,
    pub in_band: f64,
    pub mean_error: Option<f64>,
}

#[derive(Default)]
struct RepStats {
    frames: u32,
    in_band: u32,
    samples: u32,
    sum: f64,
    sum_sq: f64,
    error_sum: f64,
    reach_secs: Option<f64>,
    return_secs: Option<f64>,
}

impl RepStats {
    fn sample(&mut self, cents: f64) {
        self.samples += 1;
        self.sum += cents;
        self.sum_sq += cents * cents;
    }

    fn result(&self, complete: bool, track_error: bool) -> RepResult {
        let mean = (self.samples > 0).then(|| self.sum / self.samples as f64);
        RepResult {
            complete,
            reach_secs: self.reach_secs,
            return_secs: self.return_secs,
            mean_cents: mean,
            spread_cents: mean.map(|m| (self.sum_sq / self.samples as f64 - m * m).max(0.0).sqrt()),
            in_band: if self.frames == 0 {
                0.0
            } else {
                self.in_band as f64 / self.frames as f64
            },
            mean_error: (track_error && self.frames > 0)
                .then(|| self.error_sum / self.frames as f64),
        }
    }
}

pub struct BendTrainer {
    config: BendConfig,
    phase: BendPhase,
    running: bool,
    rep: u32,
    phase_start: f64,
    hold_start: Option<f64>,
    stats: RepStats,
    results: Vec<RepResult>,
    target: f64,
}

impl Default for BendTrainer {
    fn default() -> Self {
        Self {
            config: BendConfig::default(),
            phase: BendPhase::Idle,
            running: false,
            rep: 0,
            phase_start: 0.0,
            hold_start: None,
            stats: RepStats::default(),
            results: Vec::new(),
            target: 0.0,
        }
    }
}

impl BendTrainer {
    pub fn start(&mut self, config: BendConfig, now: f64) {
        self.config = config;
        self.config.depth_cents = config.depth_cents.clamp(5.0, 400.0);
        self.running = true;
        self.rep = 0;
        self.results.clear();
        self.begin_rep(now);
    }

    pub fn stop(&mut self) {
        self.running = false;
        self.phase = BendPhase::Idle;
        self.target = 0.0;
    }

    pub fn skip(&mut self, now: f64) {
        if !self.running || matches!(self.phase, BendPhase::Rest) {
            return;
        }
        self.finish_rep(now, false);
    }

    pub fn running(&self) -> bool {
        self.running
    }

    pub fn config(&self) -> BendConfig {
        self.config
    }

    pub fn phase(&self) -> BendPhase {
        self.phase
    }

    pub fn rep(&self) -> u32 {
        self.rep
    }

    pub fn target(&self) -> f64 {
        self.target
    }

    pub fn results(&self) -> &[RepResult] {
        &self.results
    }

    fn begin_rep(&mut self, now: f64) {
        self.stats = RepStats::default();
        self.enter(BendPhase::Anchor { progress: 0.0 }, now);
        self.target = 0.0;
    }

    fn enter(&mut self, phase: BendPhase, now: f64) {
        self.phase = phase;
        self.phase_start = now;
        self.hold_start = None;
    }

    fn finish_rep(&mut self, now: f64, complete: bool) {
        let track_error = self.config.kind == BendKind::Follow;
        self.results.push(self.stats.result(complete, track_error));
        self.rep += 1;
        self.target = 0.0;
        if self.config.reps > 0 && self.rep >= self.config.reps {
            self.running = false;
            self.phase = BendPhase::Finished;
        } else {
            self.enter(BendPhase::Rest, now);
        }
    }

    fn held(&mut self, now: f64, inside: bool, secs: f64) -> f64 {
        if !inside {
            self.hold_start = None;
            return 0.0;
        }
        let start = *self.hold_start.get_or_insert(now);
        ((now - start) / secs.max(0.05)).min(1.0)
    }

    pub fn update(&mut self, now: f64, cents: Option<f64>) {
        if !self.running {
            return;
        }
        let cents = cents.filter(|c| c.abs() <= MAX_CENTS);
        let tol = self.config.tolerance_cents;
        let depth = self.config.depth_cents;
        let near = |target: f64| cents.is_some_and(|c| (c - target).abs() <= tol);

        match self.phase {
            BendPhase::Anchor { .. } => {
                let progress = self.held(now, near(0.0), ANCHOR_SECS);
                self.phase = BendPhase::Anchor { progress };
                if progress >= 1.0 {
                    match self.config.kind {
                        BendKind::Follow => {
                            self.enter(BendPhase::Follow { progress: 0.0 }, now);
                        }
                        _ => {
                            self.target = -depth;
                            self.enter(BendPhase::Bend { progress: 0.0 }, now);
                        }
                    }
                }
            }
            BendPhase::Bend { .. } => {
                let inside = near(-depth);
                if inside && self.stats.reach_secs.is_none() {
                    self.stats.reach_secs = Some(now - self.phase_start);
                }
                match self.config.kind {
                    BendKind::Hold => {
                        if inside {
                            self.enter(BendPhase::Sustain { progress: 0.0 }, now);
                            self.update(now, cents);
                        }
                    }
                    _ => {
                        if inside && let Some(c) = cents {
                            self.stats.sample(c);
                        }
                        let progress = self.held(now, inside, self.config.hold_secs);
                        self.phase = BendPhase::Bend { progress };
                        if progress >= 1.0 {
                            self.target = 0.0;
                            self.enter(BendPhase::Return { progress: 0.0 }, now);
                        }
                    }
                }
            }
            BendPhase::Return { .. } => {
                let inside = near(0.0);
                if inside && self.stats.return_secs.is_none() {
                    self.stats.return_secs = Some(now - self.phase_start);
                }
                let progress = self.held(now, inside, RETURN_SECS);
                self.phase = BendPhase::Return { progress };
                if progress >= 1.0 {
                    self.finish_rep(now, true);
                }
            }
            BendPhase::Sustain { .. } => {
                self.stats.frames += 1;
                if near(-depth) {
                    self.stats.in_band += 1;
                }
                if let Some(c) = cents {
                    self.stats.sample(c);
                }
                let progress = ((now - self.phase_start) / self.config.hold_secs.max(0.1)).min(1.0);
                self.phase = BendPhase::Sustain { progress };
                if progress >= 1.0 {
                    self.finish_rep(now, true);
                }
            }
            BendPhase::Follow { .. } => {
                let shape = self.config.shape;
                let t = now - self.phase_start;
                self.target = shape.target(t, depth);
                self.stats.frames += 1;
                match cents {
                    Some(c) => {
                        let error = (c - self.target).abs();
                        self.stats.error_sum += error;
                        if error <= tol {
                            self.stats.in_band += 1;
                        }
                    }
                    None => self.stats.error_sum += depth.max(tol),
                }
                let progress = (t / shape.duration()).min(1.0);
                self.phase = BendPhase::Follow { progress };
                if progress >= 1.0 {
                    self.finish_rep(now, true);
                }
            }
            BendPhase::Rest => {
                if now - self.phase_start >= REST_SECS {
                    self.begin_rep(now);
                }
            }
            BendPhase::Idle | BendPhase::Finished => {}
        }
    }
}

pub fn cents_from(frequency: f64, base_frequency: f64) -> f64 {
    1200.0 * (frequency / base_frequency).log2()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f64 = 0.025;

    fn config(kind: BendKind) -> BendConfig {
        BendConfig {
            kind,
            depth_cents: 100.0,
            tolerance_cents: 15.0,
            hold_secs: 1.0,
            reps: 1,
            ..BendConfig::default()
        }
    }

    fn play(b: &mut BendTrainer, t: &mut f64, secs: f64, cents: Option<f64>) {
        let end = *t + secs;
        while *t < end - 1e-9 {
            b.update(*t, cents);
            *t += TICK;
        }
    }

    fn anchor(b: &mut BendTrainer, t: &mut f64) {
        while matches!(b.phase(), BendPhase::Anchor { .. }) {
            b.update(*t, Some(0.0));
            *t += TICK;
        }
    }

    #[test]
    fn measures_cents_between_frequencies() {
        assert!((cents_from(440.0, 440.0)).abs() < 1e-9);
        assert!((cents_from(415.3047, 440.0) + 100.0).abs() < 0.01);
    }

    mod curves {
        use super::*;

        #[test]
        fn start_and_end_at_pitch() {
            for shape in [CurveShape::Ramp, CurveShape::Wave, CurveShape::Steps] {
                assert_eq!(shape.target(0.0, 100.0), 0.0);
                assert!(shape.target(shape.duration(), 100.0).abs() < 1e-9);
            }
        }

        #[test]
        fn reach_the_full_depth() {
            assert_eq!(CurveShape::Ramp.target(3.5, 100.0), -100.0);
            assert!((CurveShape::Wave.target(2.5, 100.0) + 100.0).abs() < 1e-9);
            assert_eq!(CurveShape::Steps.target(4.5, 100.0), -100.0);
            assert_eq!(CurveShape::Steps.target(2.5, 100.0), -50.0);
        }
    }

    mod when_bending_and_returning {
        use super::*;

        #[test]
        fn waits_for_the_base_note_in_tune() {
            let mut b = BendTrainer::default();
            b.start(config(BendKind::BendReturn), 0.0);
            let mut t = 0.0;
            play(&mut b, &mut t, 1.0, Some(40.0));
            assert!(matches!(b.phase(), BendPhase::Anchor { .. }));
            play(&mut b, &mut t, 0.6, Some(2.0));
            assert!(matches!(b.phase(), BendPhase::Bend { .. }));
            assert_eq!(b.target(), -100.0);
        }

        #[test]
        fn completes_a_rep_after_bend_hold_and_return() {
            let mut b = BendTrainer::default();
            b.start(config(BendKind::BendReturn), 0.0);
            let mut t = 0.0;
            anchor(&mut b, &mut t);
            play(&mut b, &mut t, 0.5, Some(-50.0));
            while matches!(b.phase(), BendPhase::Bend { .. }) {
                b.update(t, Some(-98.0));
                t += TICK;
            }
            assert!(matches!(b.phase(), BendPhase::Return { .. }));
            play(&mut b, &mut t, 0.2, Some(-60.0));
            play(&mut b, &mut t, 0.4, Some(3.0));
            assert_eq!(b.phase(), BendPhase::Finished);
            let r = b.results()[0];
            assert!(r.complete);
            assert!((r.reach_secs.unwrap() - 0.5).abs() < 0.06);
            assert!((r.return_secs.unwrap() - 0.2).abs() < 0.06);
            assert!((r.mean_cents.unwrap() + 98.0).abs() < 1e-9);
        }

        #[test]
        fn restarts_the_hold_after_leaving_the_band() {
            let mut b = BendTrainer::default();
            b.start(config(BendKind::BendReturn), 0.0);
            let mut t = 0.0;
            play(&mut b, &mut t, 0.6, Some(0.0));
            play(&mut b, &mut t, 0.8, Some(-100.0));
            play(&mut b, &mut t, 0.1, Some(-60.0));
            play(&mut b, &mut t, 0.5, Some(-100.0));
            assert!(matches!(b.phase(), BendPhase::Bend { .. }));
        }

        #[test]
        fn rests_between_reps() {
            let mut b = BendTrainer::default();
            b.start(
                BendConfig {
                    reps: 2,
                    ..config(BendKind::BendReturn)
                },
                0.0,
            );
            let mut t = 0.0;
            play(&mut b, &mut t, 0.6, Some(0.0));
            play(&mut b, &mut t, 1.1, Some(-100.0));
            play(&mut b, &mut t, 0.4, Some(0.0));
            assert_eq!(b.phase(), BendPhase::Rest);
            assert_eq!(b.rep(), 1);
            play(&mut b, &mut t, 1.1, None);
            assert!(matches!(b.phase(), BendPhase::Anchor { .. }));
        }
    }

    mod when_holding_a_bend {
        use super::*;

        #[test]
        fn measures_time_in_band_and_spread() {
            let mut b = BendTrainer::default();
            b.start(
                BendConfig {
                    hold_secs: 2.0,
                    ..config(BendKind::Hold)
                },
                0.0,
            );
            let mut t = 0.0;
            play(&mut b, &mut t, 0.6, Some(0.0));
            play(&mut b, &mut t, 1.0, Some(-100.0));
            play(&mut b, &mut t, 1.0, Some(-140.0));
            play(&mut b, &mut t, 0.1, Some(-100.0));
            assert_eq!(b.phase(), BendPhase::Finished);
            let r = b.results()[0];
            assert!((r.in_band - 0.5).abs() < 0.05, "in band {}", r.in_band);
            assert!((r.spread_cents.unwrap() - 20.0).abs() < 1.0);
        }
    }

    mod when_following_a_curve {
        use super::*;

        #[test]
        fn scores_how_close_the_pitch_stays_to_the_line() {
            let mut b = BendTrainer::default();
            b.start(
                BendConfig {
                    shape: CurveShape::Steps,
                    ..config(BendKind::Follow)
                },
                0.0,
            );
            let mut t = 0.0;
            anchor(&mut b, &mut t);
            let start = t - TICK;
            while !matches!(b.phase(), BendPhase::Finished) {
                let target = CurveShape::Steps.target(t - start, 100.0);
                b.update(t, Some(target + 5.0));
                t += TICK;
            }
            let r = b.results()[0];
            assert!(r.in_band > 0.95);
            assert!((r.mean_error.unwrap() - 5.0).abs() < 1.0);
        }

        #[test]
        fn counts_silence_as_off_the_line() {
            let mut b = BendTrainer::default();
            b.start(config(BendKind::Follow), 0.0);
            let mut t = 0.0;
            anchor(&mut b, &mut t);
            play(&mut b, &mut t, 7.0, None);
            let r = b.results()[0];
            assert_eq!(r.in_band, 0.0);
        }
    }

    mod when_skipped {
        use super::*;

        #[test]
        fn records_an_incomplete_rep() {
            let mut b = BendTrainer::default();
            b.start(
                BendConfig {
                    reps: 3,
                    ..config(BendKind::BendReturn)
                },
                0.0,
            );
            b.skip(0.1);
            assert_eq!(b.rep(), 1);
            assert!(!b.results()[0].complete);
            assert_eq!(b.phase(), BendPhase::Rest);
        }
    }
}
