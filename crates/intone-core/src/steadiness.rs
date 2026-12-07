use std::collections::VecDeque;

#[cfg(feature = "serde")]
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq)]
#[cfg_attr(feature = "serde", derive(Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "camelCase"))]
pub struct SteadinessStats {
    pub mean_cents: f64,
    pub spread_cents: f64,
    pub samples: usize,
}

pub struct Steadiness {
    samples: VecDeque<Option<(i32, f64)>>,
    capacity: usize,
    min_samples: usize,
}

impl Steadiness {
    pub fn new(capacity: usize, min_samples: usize) -> Self {
        Self {
            samples: VecDeque::with_capacity(capacity),
            capacity,
            min_samples,
        }
    }

    pub fn push(&mut self, midi: Option<i32>, cents: Option<f64>) {
        if self.samples.len() == self.capacity {
            self.samples.pop_front();
        }
        self.samples.push_back(midi.zip(cents));
    }

    pub fn clear(&mut self) {
        self.samples.clear();
    }

    pub fn stats(&self, midi: i32) -> Option<SteadinessStats> {
        let values: Vec<f64> = self
            .samples
            .iter()
            .flatten()
            .filter(|(m, _)| *m == midi)
            .map(|(_, c)| *c)
            .collect();
        if values.len() < self.min_samples {
            return None;
        }
        let n = values.len() as f64;
        let mean = values.iter().sum::<f64>() / n;
        let var = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / n;
        Some(SteadinessStats {
            mean_cents: mean,
            spread_cents: var.sqrt(),
            samples: values.len(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn needs_enough_samples_of_the_note() {
        let mut s = Steadiness::new(80, 10);
        for _ in 0..9 {
            s.push(Some(69), Some(0.0));
        }
        assert!(s.stats(69).is_none());
        s.push(Some(69), Some(0.0));
        assert!(s.stats(69).is_some());
    }

    #[test]
    fn computes_mean_and_spread_for_one_note() {
        let mut s = Steadiness::new(80, 4);
        for c in [-2.0, 2.0, -2.0, 2.0] {
            s.push(Some(69), Some(c));
        }
        s.push(Some(71), Some(40.0));
        s.push(None, None);
        let st = s.stats(69).unwrap();
        assert!(st.mean_cents.abs() < 1e-9);
        assert!((st.spread_cents - 2.0).abs() < 1e-9);
        assert_eq!(st.samples, 4);
    }

    #[test]
    fn forgets_old_samples() {
        let mut s = Steadiness::new(4, 1);
        s.push(Some(60), Some(10.0));
        for _ in 0..4 {
            s.push(Some(69), Some(0.0));
        }
        assert!(s.stats(60).is_none());
    }
}
