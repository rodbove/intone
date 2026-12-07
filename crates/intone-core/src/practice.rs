#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::music::{Note, Spelling, is_natural};

const WRONG_NOTE_DELAY: f64 = 0.35;
const SUCCESS_PAUSE: f64 = 0.9;
const AFTER_SUCCESS_MUTE: f64 = 0.3;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub enum TargetSpelling {
    Sharps,
    Flats,
    Mixed,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct PracticeConfig {
    pub low: i32,
    pub high: i32,
    pub accidentals: bool,
    pub spelling: TargetSpelling,
    pub tolerance_cents: f64,
    pub hold_secs: f64,
}

impl Default for PracticeConfig {
    fn default() -> Self {
        Self {
            low: 60,
            high: 84,
            accidentals: true,
            spelling: TargetSpelling::Flats,
            tolerance_cents: 15.0,
            hold_secs: 0.6,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct Score {
    pub correct: u32,
    pub first_try: u32,
    pub streak: u32,
    pub best_streak: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(tag = "kind", rename_all = "camelCase"))]
pub enum Phase {
    Idle,
    Listening,
    Holding { progress: f64 },
    OutOfTune { cents: f64 },
    WrongNote { played: i32 },
    Success,
}

pub struct Practice {
    config: PracticeConfig,
    running: bool,
    target: Option<Note>,
    phase: Phase,
    score: Score,
    hold_start: Option<f64>,
    wrong_start: Option<f64>,
    missed: bool,
    muted_until: f64,
    success_at: Option<f64>,
    rng: u64,
}

impl Practice {
    pub fn new(seed: u64) -> Self {
        Self {
            config: PracticeConfig::default(),
            running: false,
            target: None,
            phase: Phase::Idle,
            score: Score::default(),
            hold_start: None,
            wrong_start: None,
            missed: false,
            muted_until: 0.0,
            success_at: None,
            rng: seed | 1,
        }
    }

    pub fn running(&self) -> bool {
        self.running
    }

    pub fn target(&self) -> Option<Note> {
        self.target
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn score(&self) -> Score {
        self.score
    }

    pub fn config(&self) -> PracticeConfig {
        self.config
    }

    pub fn set_config(&mut self, config: PracticeConfig) {
        self.config = config;
    }

    pub fn start(&mut self, config: PracticeConfig) {
        self.config = config;
        self.running = true;
        self.target = None;
        self.next_target();
    }

    pub fn stop(&mut self) {
        self.running = false;
        self.target = None;
        self.phase = Phase::Idle;
        self.success_at = None;
    }

    pub fn skip(&mut self) {
        if !self.running {
            return;
        }
        self.score.streak = 0;
        self.next_target();
    }

    pub fn reset_score(&mut self) {
        self.score = Score::default();
    }

    pub fn mute_until(&mut self, t: f64) {
        self.muted_until = self.muted_until.max(t);
        self.hold_start = None;
    }

    pub fn update(&mut self, now: f64, written: Option<i32>, cents: Option<f64>) {
        if !self.running {
            return;
        }
        if let Some(at) = self.success_at {
            if now - at >= SUCCESS_PAUSE {
                self.next_target();
                self.muted_until = now + AFTER_SUCCESS_MUTE;
            }
            return;
        }
        if now < self.muted_until {
            return;
        }
        let Some(target) = self.target else { return };
        let (Some(played), Some(cents)) = (written, cents) else {
            self.hold_start = None;
            self.wrong_start = None;
            self.phase = Phase::Listening;
            return;
        };

        if played != target.midi() {
            self.hold_start = None;
            let since = *self.wrong_start.get_or_insert(now);
            if now - since >= WRONG_NOTE_DELAY {
                self.phase = Phase::WrongNote { played };
                if !self.missed {
                    self.missed = true;
                    self.score.streak = 0;
                }
            }
            return;
        }

        self.wrong_start = None;
        if cents.abs() > self.config.tolerance_cents {
            self.hold_start = None;
            self.phase = Phase::OutOfTune { cents };
            return;
        }

        let start = *self.hold_start.get_or_insert(now);
        let progress = ((now - start) / self.config.hold_secs.max(0.05)).min(1.0);
        self.phase = Phase::Holding { progress };
        if progress >= 1.0 {
            self.succeed(now);
        }
    }

    fn succeed(&mut self, now: f64) {
        self.score.correct += 1;
        if !self.missed {
            self.score.first_try += 1;
            self.score.streak += 1;
            self.score.best_streak = self.score.best_streak.max(self.score.streak);
        }
        self.phase = Phase::Success;
        self.success_at = Some(now);
    }

    fn next_target(&mut self) {
        let (low, high) = if self.config.low <= self.config.high {
            (self.config.low, self.config.high)
        } else {
            (self.config.high, self.config.low)
        };
        let mut pool: Vec<i32> = (low..=high)
            .filter(|&m| self.config.accidentals || is_natural(m))
            .collect();
        if pool.is_empty() {
            pool.push(low);
        }
        if let Some(prev) = self.target
            && pool.len() > 1
        {
            pool.retain(|&m| m != prev.midi());
        }
        let midi = pool[(self.next_rand() % pool.len() as u64) as usize];
        let coin = self.next_rand() & 1 == 0;
        let spelling = match self.config.spelling {
            TargetSpelling::Sharps => Spelling::Sharps,
            TargetSpelling::Flats => Spelling::Flats,
            TargetSpelling::Mixed if coin => Spelling::Sharps,
            TargetSpelling::Mixed => Spelling::Flats,
        };
        self.target = Some(Note::from_midi(midi, spelling));
        self.phase = Phase::Listening;
        self.hold_start = None;
        self.wrong_start = None;
        self.missed = false;
        self.success_at = None;
    }

    fn next_rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.rng = x;
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f64 = 0.025;

    fn single_note(midi: i32) -> PracticeConfig {
        PracticeConfig {
            low: midi,
            high: midi,
            ..PracticeConfig::default()
        }
    }

    fn play(p: &mut Practice, t: &mut f64, secs: f64, written: Option<i32>, cents: Option<f64>) {
        let end = *t + secs;
        while *t < end {
            p.update(*t, written, cents);
            *t += TICK;
        }
    }

    #[test]
    fn picks_targets_inside_the_range() {
        let mut p = Practice::new(1);
        let config = PracticeConfig {
            low: 60,
            high: 72,
            accidentals: false,
            ..PracticeConfig::default()
        };
        p.start(config);
        for _ in 0..200 {
            let m = p.target().unwrap().midi();
            assert!((60..=72).contains(&m));
            assert!(is_natural(m));
            p.skip();
        }
    }

    #[test]
    fn never_repeats_the_same_target_twice_in_a_row() {
        let mut p = Practice::new(7);
        p.start(PracticeConfig {
            low: 60,
            high: 62,
            ..PracticeConfig::default()
        });
        let mut prev = p.target().unwrap().midi();
        for _ in 0..100 {
            p.skip();
            let m = p.target().unwrap().midi();
            assert_ne!(m, prev);
            prev = m;
        }
    }

    #[test]
    fn mixes_spellings_when_asked() {
        let mut p = Practice::new(3);
        p.start(PracticeConfig {
            low: 61,
            high: 61,
            spelling: TargetSpelling::Mixed,
            ..PracticeConfig::default()
        });
        let mut seen = std::collections::HashSet::new();
        for _ in 0..50 {
            seen.insert(p.target().unwrap().accidental);
            p.skip();
        }
        assert_eq!(seen.len(), 2);
    }

    mod when_the_right_note_is_held_in_tune {
        use super::*;

        #[test]
        fn scores_after_the_hold_time() {
            let mut p = Practice::new(1);
            p.start(single_note(70));
            let mut t = 0.0;
            play(&mut p, &mut t, 0.5, Some(70), Some(3.0));
            assert!(matches!(p.phase(), Phase::Holding { .. }));
            play(&mut p, &mut t, 0.2, Some(70), Some(3.0));
            assert_eq!(p.phase(), Phase::Success);
            assert_eq!(
                p.score(),
                Score {
                    correct: 1,
                    first_try: 1,
                    streak: 1,
                    best_streak: 1
                }
            );
        }

        #[test]
        fn moves_to_a_new_target_after_a_pause() {
            let mut p = Practice::new(1);
            p.start(PracticeConfig {
                low: 60,
                high: 72,
                ..PracticeConfig::default()
            });
            let target = p.target().unwrap().midi();
            let mut t = 0.0;
            play(&mut p, &mut t, 0.7, Some(target), Some(0.0));
            assert_eq!(p.phase(), Phase::Success);
            play(&mut p, &mut t, 1.0, Some(target), Some(0.0));
            assert_ne!(p.target().unwrap().midi(), target);
            assert_eq!(p.phase(), Phase::Listening);
        }
    }

    mod when_the_right_note_is_out_of_tune {
        use super::*;

        #[test]
        fn reports_the_cents_and_does_not_score() {
            let mut p = Practice::new(1);
            p.start(single_note(70));
            let mut t = 0.0;
            play(&mut p, &mut t, 2.0, Some(70), Some(30.0));
            assert_eq!(p.phase(), Phase::OutOfTune { cents: 30.0 });
            assert_eq!(p.score().correct, 0);
        }
    }

    mod when_a_wrong_note_is_played {
        use super::*;

        #[test]
        fn waits_before_reporting_it() {
            let mut p = Practice::new(1);
            p.start(single_note(70));
            let mut t = 0.0;
            play(&mut p, &mut t, 0.2, Some(72), Some(0.0));
            assert_eq!(p.phase(), Phase::Listening);
            play(&mut p, &mut t, 0.3, Some(72), Some(0.0));
            assert_eq!(p.phase(), Phase::WrongNote { played: 72 });
        }

        #[test]
        fn counts_a_later_success_but_not_as_first_try() {
            let mut p = Practice::new(1);
            p.start(single_note(70));
            let mut t = 0.0;
            play(&mut p, &mut t, 0.5, Some(72), Some(0.0));
            play(&mut p, &mut t, 0.7, Some(70), Some(0.0));
            assert_eq!(
                p.score(),
                Score {
                    correct: 1,
                    first_try: 0,
                    streak: 0,
                    best_streak: 0
                }
            );
        }
    }

    mod when_muted {
        use super::*;

        #[test]
        fn ignores_input_until_the_mute_ends() {
            let mut p = Practice::new(1);
            p.start(single_note(70));
            p.mute_until(1.0);
            let mut t = 0.0;
            play(&mut p, &mut t, 0.9, Some(70), Some(0.0));
            assert_eq!(p.phase(), Phase::Listening);
            play(&mut p, &mut t, 0.8, Some(70), Some(0.0));
            assert_eq!(p.phase(), Phase::Success);
        }
    }

    mod when_skipped {
        use super::*;

        #[test]
        fn resets_the_streak() {
            let mut p = Practice::new(1);
            p.start(PracticeConfig {
                low: 60,
                high: 72,
                ..PracticeConfig::default()
            });
            let mut t = 0.0;
            let target = p.target().unwrap().midi();
            play(&mut p, &mut t, 0.7, Some(target), Some(0.0));
            assert_eq!(p.score().streak, 1);
            p.skip();
            assert_eq!(p.score().streak, 0);
            assert_eq!(p.score().correct, 1);
        }
    }

    mod when_stopped {
        use super::*;

        #[test]
        fn clears_the_target_and_ignores_input() {
            let mut p = Practice::new(1);
            p.start(single_note(70));
            p.stop();
            let mut t = 0.0;
            play(&mut p, &mut t, 1.0, Some(70), Some(0.0));
            assert_eq!(p.target(), None);
            assert_eq!(p.phase(), Phase::Idle);
            assert_eq!(p.score().correct, 0);
        }
    }
}
