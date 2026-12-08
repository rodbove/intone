use std::sync::{Arc, Mutex};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{FromSample, SampleFormat, SizedSample, StreamConfig};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InputDevice {
    pub id: String,
    pub name: String,
    pub channels: u16,
    pub is_default: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioStatus {
    pub device_id: String,
    pub device_name: String,
    pub channel: u16,
    pub channels: u16,
    pub sample_rate: u32,
}

pub struct SampleRing {
    buf: Vec<f32>,
    pos: usize,
}

impl SampleRing {
    pub fn new(size: usize) -> Self {
        Self {
            buf: vec![0.0; size],
            pos: 0,
        }
    }

    pub fn clear(&mut self) {
        self.buf.fill(0.0);
        self.pos = 0;
    }

    fn push(&mut self, v: f32) {
        self.buf[self.pos] = v;
        self.pos = (self.pos + 1) % self.buf.len();
    }

    pub fn latest(&self, out: &mut [f32]) {
        let n = out.len().min(self.buf.len());
        let start = (self.pos + self.buf.len() - n) % self.buf.len();
        let first = (self.buf.len() - start).min(n);
        out[..first].copy_from_slice(&self.buf[start..start + first]);
        out[first..n].copy_from_slice(&self.buf[..n - first]);
    }
}

pub struct Capture {
    _stream: cpal::Stream,
    pub status: AudioStatus,
}

fn device_name(device: &cpal::Device) -> String {
    device
        .description()
        .map(|d| d.name().to_string())
        .unwrap_or_else(|_| device.to_string())
}

fn device_id(device: &cpal::Device) -> Option<String> {
    device.id().ok().map(|id| id.to_string())
}

fn max_input_channels(device: &cpal::Device) -> u16 {
    device
        .supported_input_configs()
        .map(|configs| configs.map(|c| c.channels()).max().unwrap_or(0))
        .unwrap_or(0)
}

pub fn list_input_devices() -> Result<Vec<InputDevice>, String> {
    let host = cpal::default_host();
    let default_id = host.default_input_device().and_then(|d| device_id(&d));
    let devices = host.input_devices().map_err(|e| e.to_string())?;
    Ok(devices
        .filter_map(|d| {
            let id = device_id(&d)?;
            let channels = max_input_channels(&d);
            (channels > 0).then(|| InputDevice {
                is_default: Some(&id) == default_id.as_ref(),
                name: device_name(&d),
                id,
                channels,
            })
        })
        .collect())
}

fn find_device(id: Option<&str>) -> Result<cpal::Device, String> {
    let host = cpal::default_host();
    match id {
        Some(id) => {
            let parsed = id.parse().map_err(|_| format!("invalid device id: {id}"))?;
            host.device_by_id(&parsed)
                .ok_or_else(|| "input device not found".to_string())
        }
        None => host
            .default_input_device()
            .ok_or_else(|| "no default input device".to_string()),
    }
}

fn pick_config(device: &cpal::Device) -> Result<(StreamConfig, SampleFormat), String> {
    let default = device.default_input_config().map_err(|e| e.to_string())?;
    let rate = default.sample_rate();
    let format = default.sample_format();
    let widest = device
        .supported_input_configs()
        .ok()
        .and_then(|configs| {
            configs
                .filter(|c| c.sample_format() == format && c.contains_rate(rate))
                .max_by_key(|c| c.channels())
        })
        .map(|c| c.with_sample_rate(rate));
    let chosen = widest.unwrap_or(default);
    Ok((chosen.config(), chosen.sample_format()))
}

fn build<T>(
    device: &cpal::Device,
    config: StreamConfig,
    channel: usize,
    ring: Arc<Mutex<SampleRing>>,
    on_error: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<cpal::Stream, String>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let stride = config.channels as usize;
    device
        .build_input_stream::<T, _, _>(
            config,
            move |data: &[T], _| {
                if let Ok(mut r) = ring.lock() {
                    for frame in data.chunks_exact(stride) {
                        r.push(frame[channel].to_sample::<f32>());
                    }
                }
            },
            on_error,
            None,
        )
        .map_err(|e| e.to_string())
}

pub fn open_input(
    id: Option<&str>,
    channel: u16,
    ring: Arc<Mutex<SampleRing>>,
    on_error: impl FnMut(cpal::Error) + Send + 'static,
) -> Result<Capture, String> {
    let device = find_device(id)?;
    let (config, format) = pick_config(&device)?;
    let channels = config.channels;
    let channel = channel.min(channels.saturating_sub(1));
    let sample_rate = config.sample_rate;
    let ch = channel as usize;

    let stream = match format {
        SampleFormat::F32 => build::<f32>(&device, config, ch, ring, on_error),
        SampleFormat::F64 => build::<f64>(&device, config, ch, ring, on_error),
        SampleFormat::I8 => build::<i8>(&device, config, ch, ring, on_error),
        SampleFormat::I16 => build::<i16>(&device, config, ch, ring, on_error),
        SampleFormat::I24 => build::<cpal::I24>(&device, config, ch, ring, on_error),
        SampleFormat::I32 => build::<i32>(&device, config, ch, ring, on_error),
        SampleFormat::U8 => build::<u8>(&device, config, ch, ring, on_error),
        SampleFormat::U16 => build::<u16>(&device, config, ch, ring, on_error),
        other => Err(format!("unsupported sample format: {other}")),
    }?;
    stream.play().map_err(|e| e.to_string())?;

    Ok(Capture {
        _stream: stream,
        status: AudioStatus {
            device_id: device_id(&device).unwrap_or_default(),
            device_name: device_name(&device),
            channel,
            channels,
            sample_rate,
        },
    })
}

fn tone_sample(t: f64, freq: f64, duration: f64) -> f32 {
    let attack = (t / 0.04).min(1.0);
    let release = ((duration - t) / 0.3).clamp(0.0, 1.0);
    let wave: f64 = [(1.0, 1.0), (2.0, 0.45), (3.0, 0.25), (4.0, 0.12)]
        .iter()
        .map(|(k, a)| a * (std::f64::consts::TAU * freq * k * t).sin())
        .sum();
    (0.14 * wave * attack * release) as f32
}

fn output_stream<T>(
    device: &cpal::Device,
    config: StreamConfig,
    mut render: impl FnMut(f64) -> f32 + Send + 'static,
) -> Result<cpal::Stream, String>
where
    T: SizedSample + FromSample<f32>,
{
    let rate = config.sample_rate as f64;
    let stride = config.channels as usize;
    let mut n: u64 = 0;
    device
        .build_output_stream::<T, _, _>(
            config,
            move |data: &mut [T], _| {
                for frame in data.chunks_exact_mut(stride) {
                    frame.fill(T::from_sample(render(n as f64 / rate)));
                    n += 1;
                }
            },
            |_| {},
            None,
        )
        .map_err(|e| e.to_string())
}

fn open_output(render: impl FnMut(f64) -> f32 + Send + 'static) -> Result<cpal::Stream, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or_else(|| "no output device".to_string())?;
    let supported = device.default_output_config().map_err(|e| e.to_string())?;
    let config = supported.config();
    let stream = match supported.sample_format() {
        SampleFormat::F32 => output_stream::<f32>(&device, config, render),
        SampleFormat::F64 => output_stream::<f64>(&device, config, render),
        SampleFormat::I16 => output_stream::<i16>(&device, config, render),
        SampleFormat::I32 => output_stream::<i32>(&device, config, render),
        SampleFormat::U16 => output_stream::<u16>(&device, config, render),
        other => Err(format!("unsupported output format: {other}")),
    }?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}

pub fn play_sequence(freqs: Vec<f64>, note_secs: f64) -> Result<(), String> {
    let total = note_secs * freqs.len() as f64;
    let stream = open_output(move |t| {
        let i = (t / note_secs) as usize;
        match freqs.get(i) {
            Some(&f) => tone_sample(t - i as f64 * note_secs, f, note_secs),
            None => 0.0,
        }
    })?;
    std::thread::sleep(std::time::Duration::from_secs_f64(total + 0.1));
    drop(stream);
    Ok(())
}

pub fn play_tone(freq: f64, duration: f64) -> Result<(), String> {
    play_sequence(vec![freq], duration)
}

const CLICK_SECS: f64 = 0.035;

fn click_sample(t: f64, bpm: f64, beats_per_bar: u32, volume: f64) -> f32 {
    let beat_len = 60.0 / bpm;
    let beat = (t / beat_len).floor();
    let pos = t - beat * beat_len;
    if pos >= CLICK_SECS {
        return 0.0;
    }
    let accent = (beat as u64).is_multiple_of(beats_per_bar.max(1) as u64);
    let freq = if accent { 1760.0 } else { 1320.0 };
    let gain = if accent { 1.0 } else { 0.7 };
    let env = (-pos / 0.007).exp();
    (volume * gain * env * (std::f64::consts::TAU * freq * pos).sin()) as f32
}

pub fn start_metronome(bpm: f64, beats_per_bar: u32, volume: f64) -> Result<cpal::Stream, String> {
    let bpm = bpm.max(1.0);
    let volume = volume.clamp(0.0, 1.0) * 0.5;
    open_output(move |t| click_sample(t, bpm, beats_per_bar, volume))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ring_returns_latest_samples_in_order() {
        let mut r = SampleRing::new(5);
        for v in 1..=7 {
            r.push(v as f32);
        }
        let mut out = [0.0; 3];
        r.latest(&mut out);
        assert_eq!(out, [5.0, 6.0, 7.0]);
        let mut all = [0.0; 5];
        r.latest(&mut all);
        assert_eq!(all, [3.0, 4.0, 5.0, 6.0, 7.0]);
    }

    mod metronome {
        use super::*;

        #[test]
        fn clicks_at_the_start_of_each_beat() {
            assert!(click_sample(0.0005, 120.0, 4, 1.0).abs() > 0.0);
            assert_eq!(click_sample(0.2, 120.0, 4, 1.0), 0.0);
            assert!(click_sample(0.5005, 120.0, 4, 1.0).abs() > 0.0);
        }

        #[test]
        fn is_silent_at_zero_volume() {
            assert_eq!(click_sample(0.0005, 120.0, 4, 0.0), 0.0);
        }
    }
}
