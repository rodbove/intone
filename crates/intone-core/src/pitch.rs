use std::sync::Arc;

use realfft::num_complex::Complex;
use realfft::{ComplexToReal, RealFftPlanner, RealToComplex};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pitch {
    pub frequency: f64,
    pub clarity: f64,
}

pub struct Yin {
    sample_rate: f64,
    frame: usize,
    window: usize,
    tau_min: usize,
    tau_max: usize,
    threshold: f64,
    fallback_threshold: f64,
    r2c: Arc<dyn RealToComplex<f64>>,
    c2r: Arc<dyn ComplexToReal<f64>>,
    signal: Vec<f64>,
    head: Vec<f64>,
    spec_signal: Vec<Complex<f64>>,
    spec_head: Vec<Complex<f64>>,
    corr: Vec<f64>,
    energy: Vec<f64>,
    cmnd: Vec<f64>,
}

impl Yin {
    pub fn new(sample_rate: u32, frame: usize) -> Self {
        Self::with_range(sample_rate, frame, 45.0, 2200.0)
    }

    pub fn with_range(sample_rate: u32, frame: usize, fmin: f64, fmax: f64) -> Self {
        let sr = sample_rate as f64;
        let window = frame / 2;
        let tau_max = window.min((sr / fmin) as usize + 2);
        let tau_min = ((sr / fmax) as usize).max(2);
        let size = (frame + window).next_power_of_two();
        let mut planner = RealFftPlanner::<f64>::new();
        let r2c = planner.plan_fft_forward(size);
        let c2r = planner.plan_fft_inverse(size);
        Self {
            sample_rate: sr,
            frame,
            window,
            tau_min,
            tau_max,
            threshold: 0.12,
            fallback_threshold: 0.25,
            signal: r2c.make_input_vec(),
            head: r2c.make_input_vec(),
            spec_signal: r2c.make_output_vec(),
            spec_head: r2c.make_output_vec(),
            corr: c2r.make_output_vec(),
            energy: vec![0.0; frame + 1],
            cmnd: vec![1.0; tau_max],
            r2c,
            c2r,
        }
    }

    pub fn frame_size(&self) -> usize {
        self.frame
    }

    pub fn detect(&mut self, input: &[f32]) -> Option<Pitch> {
        let x = &input[input.len().saturating_sub(self.frame)..];
        if x.len() < self.frame {
            return None;
        }
        let mean = x.iter().map(|&v| v as f64).sum::<f64>() / x.len() as f64;

        self.signal.fill(0.0);
        self.head.fill(0.0);
        for (i, &v) in x.iter().enumerate() {
            self.signal[i] = v as f64 - mean;
        }
        self.head[..self.window].copy_from_slice(&self.signal[..self.window]);

        self.energy[0] = 0.0;
        for i in 0..self.frame {
            self.energy[i + 1] = self.energy[i] + self.signal[i] * self.signal[i];
        }

        self.r2c
            .process(&mut self.signal, &mut self.spec_signal)
            .ok()?;
        self.r2c.process(&mut self.head, &mut self.spec_head).ok()?;
        for (s, h) in self.spec_signal.iter_mut().zip(self.spec_head.iter()) {
            *s *= h.conj();
        }
        self.c2r
            .process(&mut self.spec_signal, &mut self.corr)
            .ok()?;
        let norm = 1.0 / self.corr.len() as f64;

        let e0 = self.energy[self.window];
        let mut running = 0.0;
        self.cmnd[0] = 1.0;
        for tau in 1..self.tau_max {
            let etau = self.energy[self.window + tau] - self.energy[tau];
            let d = (e0 + etau - 2.0 * self.corr[tau] * norm).max(0.0);
            running += d;
            self.cmnd[tau] = if running > 0.0 {
                d * tau as f64 / running
            } else {
                1.0
            };
        }

        let tau = self.pick_tau()?;
        let refined = self.refine(tau);
        Some(Pitch {
            frequency: self.sample_rate / refined,
            clarity: 1.0 - self.cmnd[tau],
        })
    }

    fn pick_tau(&self) -> Option<usize> {
        let last = self.tau_max - 1;
        let mut i = self.tau_min;
        while i < last {
            if self.cmnd[i] < self.threshold {
                while i + 1 < last && self.cmnd[i + 1] < self.cmnd[i] {
                    i += 1;
                }
                return Some(i);
            }
            i += 1;
        }
        let (best, value) = (self.tau_min..last)
            .map(|t| (t, self.cmnd[t]))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        (value <= self.fallback_threshold).then_some(best)
    }

    fn refine(&self, tau: usize) -> f64 {
        if tau < 1 || tau + 1 >= self.tau_max {
            return tau as f64;
        }
        let (a, b, c) = (self.cmnd[tau - 1], self.cmnd[tau], self.cmnd[tau + 1]);
        let denom = a - 2.0 * b + c;
        if denom.abs() < 1e-12 {
            return tau as f64;
        }
        tau as f64 + (0.5 * (a - c) / denom).clamp(-1.0, 1.0)
    }
}

pub fn rms_db(x: &[f32]) -> f64 {
    if x.is_empty() {
        return -120.0;
    }
    let sum: f64 = x.iter().map(|&v| (v as f64) * (v as f64)).sum();
    20.0 * ((sum / x.len() as f64).sqrt() + 1e-12).log10()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::music::freq_to_midi;

    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((self.0 >> 11) as f64 / (1u64 << 53) as f64) * 2.0 - 1.0
        }
    }

    fn tone(sr: u32, n: usize, f: f64, harmonics: &[f64], noise: f64, seed: u64) -> Vec<f32> {
        let mut rng = Lcg(seed);
        (0..n)
            .map(|i| {
                let t = i as f64 / sr as f64;
                let s: f64 = harmonics
                    .iter()
                    .enumerate()
                    .map(|(k, a)| {
                        a * (2.0 * std::f64::consts::PI * f * (k + 1) as f64 * t + k as f64).sin()
                    })
                    .sum();
                (0.3 * s + noise * rng.next()) as f32
            })
            .collect()
    }

    fn cents_error(est: f64, f: f64) -> f64 {
        (freq_to_midi(est, 440.0) - freq_to_midi(f, 440.0)) * 100.0
    }

    const SAX_LIKE: [f64; 4] = [1.0, 0.6, 0.4, 0.2];

    fn sweep(sr: u32, frame: usize, freqs: &[f64], max_cents: f64) {
        let mut yin = Yin::new(sr, frame);
        for &f in freqs {
            let x = tone(sr, frame, f, &SAX_LIKE, 0.01, f as u64);
            let p = yin
                .detect(&x)
                .unwrap_or_else(|| panic!("no pitch at {f} Hz"));
            let err = cents_error(p.frequency, f);
            assert!(
                err.abs() <= max_cents,
                "{f} Hz -> {} Hz ({err:+.2} cents)",
                p.frequency
            );
            assert!(p.clarity > 0.9, "{f} Hz clarity {}", p.clarity);
        }
    }

    #[test]
    fn is_within_one_cent_below_1khz_at_48k() {
        sweep(
            48_000,
            4096,
            &[
                51.91, 55.0, 103.83, 138.59, 207.65, 233.08, 311.13, 440.0, 466.16, 698.46, 880.0,
                987.77,
            ],
            1.0,
        );
    }

    #[test]
    fn is_within_two_cents_above_1khz_at_48k() {
        sweep(
            48_000,
            4096,
            &[1046.5, 1244.5, 1396.9, 1567.98, 1760.0],
            2.0,
        );
    }

    #[test]
    fn is_within_one_cent_below_1khz_at_44_1k() {
        sweep(44_100, 4096, &[55.0, 138.59, 233.08, 440.0, 880.0], 1.0);
    }

    #[test]
    fn finds_fundamental_when_overtones_dominate() {
        let mut yin = Yin::new(48_000, 4096);
        for f in [103.83, 138.59, 207.65] {
            let x = tone(48_000, 4096, f, &[0.3, 1.0, 0.6, 0.3], 0.01, 7);
            let p = yin.detect(&x).expect("pitch");
            assert!(
                cents_error(p.frequency, f).abs() < 2.0,
                "{f} Hz -> {}",
                p.frequency
            );
        }
    }

    #[test]
    fn rejects_silence_and_noise() {
        let mut yin = Yin::new(48_000, 4096);
        assert!(yin.detect(&vec![0.0; 4096]).is_none());
        let mut rng = Lcg(42);
        let noise: Vec<f32> = (0..4096).map(|_| (0.3 * rng.next()) as f32).collect();
        assert!(yin.detect(&noise).map_or(true, |p| p.clarity < 0.8));
    }

    #[test]
    fn rejects_short_input() {
        let mut yin = Yin::new(48_000, 4096);
        assert!(yin.detect(&[0.1; 100]).is_none());
    }

    #[test]
    fn measures_rms_in_db() {
        assert!(rms_db(&[0.0; 64]) < -100.0);
        assert!((rms_db(&[1.0; 64])).abs() < 1e-6);
        assert!((rms_db(&[0.5, -0.5]) - (-6.0206)).abs() < 1e-3);
    }
}
