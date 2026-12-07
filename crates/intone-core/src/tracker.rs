use std::collections::VecDeque;

pub struct NoteTracker {
    history: VecDeque<Option<i32>>,
    window: usize,
    needed: usize,
    silence_frames: usize,
    silent: usize,
    stable: Option<i32>,
    cents: f64,
    smoothing: f64,
}

impl Default for NoteTracker {
    fn default() -> Self {
        Self::new(5, 3, 4, 0.35)
    }
}

impl NoteTracker {
    pub fn new(window: usize, needed: usize, silence_frames: usize, smoothing: f64) -> Self {
        Self {
            history: VecDeque::with_capacity(window),
            window,
            needed,
            silence_frames,
            silent: 0,
            stable: None,
            cents: 0.0,
            smoothing,
        }
    }

    pub fn stable(&self) -> Option<i32> {
        self.stable
    }

    pub fn cents(&self) -> Option<f64> {
        self.stable.map(|_| self.cents)
    }

    pub fn reset(&mut self) {
        self.history.clear();
        self.silent = 0;
        self.stable = None;
        self.cents = 0.0;
    }

    pub fn update(&mut self, midi: Option<f64>) {
        if self.history.len() == self.window {
            self.history.pop_front();
        }
        let Some(m) = midi else {
            self.history.push_back(None);
            self.silent += 1;
            if self.silent >= self.silence_frames {
                self.stable = None;
            }
            return;
        };
        self.silent = 0;
        let rounded = m.round() as i32;
        self.history.push_back(Some(rounded));

        if let Some((top, count)) = self.most_common() {
            if count >= self.needed && Some(top) != self.stable {
                self.stable = Some(top);
                self.cents = (m - top as f64) * 100.0;
            }
        }
        if let Some(s) = self.stable {
            if (m - s as f64).abs() < 0.75 {
                let c = (m - s as f64) * 100.0;
                self.cents += self.smoothing * (c - self.cents);
            }
        }
    }

    fn most_common(&self) -> Option<(i32, usize)> {
        let mut best: Option<(i32, usize)> = None;
        for v in self.history.iter().flatten() {
            let count = self.history.iter().filter(|h| **h == Some(*v)).count();
            if best.is_none_or(|(_, c)| count > c) {
                best = Some((*v, count));
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locks_after_enough_agreeing_frames() {
        let mut t = NoteTracker::default();
        t.update(Some(69.02));
        t.update(Some(69.01));
        assert_eq!(t.stable(), None);
        t.update(Some(69.03));
        assert_eq!(t.stable(), Some(69));
    }

    #[test]
    fn ignores_single_outliers() {
        let mut t = NoteTracker::default();
        for _ in 0..5 {
            t.update(Some(69.0));
        }
        t.update(Some(81.0));
        assert_eq!(t.stable(), Some(69));
    }

    #[test]
    fn switches_note_once_new_one_dominates() {
        let mut t = NoteTracker::default();
        for _ in 0..5 {
            t.update(Some(69.0));
        }
        for _ in 0..3 {
            t.update(Some(71.0));
        }
        assert_eq!(t.stable(), Some(71));
    }

    #[test]
    fn smooths_cents_toward_input() {
        let mut t = NoteTracker::default();
        for _ in 0..3 {
            t.update(Some(69.0));
        }
        for _ in 0..30 {
            t.update(Some(69.1));
        }
        let c = t.cents().unwrap();
        assert!((c - 10.0).abs() < 0.5, "cents {c}");
    }

    #[test]
    fn clears_after_silence() {
        let mut t = NoteTracker::default();
        for _ in 0..5 {
            t.update(Some(69.0));
        }
        for _ in 0..3 {
            t.update(None);
        }
        assert_eq!(t.stable(), Some(69));
        t.update(None);
        assert_eq!(t.stable(), None);
        assert_eq!(t.cents(), None);
    }
}
