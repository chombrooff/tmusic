use std::sync::Arc;
use std::time::Duration;

use rustfft::{Fft, FftPlanner, num_complex::Complex};

#[derive(Debug, Clone, PartialEq)]
pub enum VisualizerMode {
    Off,
    Bars,
    Radial,
    Wave,
    MirrorBars,
    Pulse,
    DynamicFrequency,
}

impl VisualizerMode {
    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "off" => Some(VisualizerMode::Off),
            "bars" => Some(VisualizerMode::Bars),
            "radial" | "circle" => Some(VisualizerMode::Radial),
            "wave" => Some(VisualizerMode::Wave),
            "mirror" | "mirrorbars" => Some(VisualizerMode::MirrorBars),
            "pulse" => Some(VisualizerMode::Pulse),
            "dynamic" | "dynamicfrequency" => Some(VisualizerMode::DynamicFrequency),
            _ => None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            VisualizerMode::Off => "Off",
            VisualizerMode::Bars => "Bars",
            VisualizerMode::Radial => "Radial",
            VisualizerMode::Wave => "Wave",
            VisualizerMode::MirrorBars => "Mirror Bars",
            VisualizerMode::Pulse => "Pulse",
            VisualizerMode::DynamicFrequency => "Dynamic",
        }
    }

    pub fn next(&self) -> Self {
        match self {
            VisualizerMode::Off => VisualizerMode::Bars,
            VisualizerMode::Bars => VisualizerMode::Radial,
            VisualizerMode::Radial => VisualizerMode::Wave,
            VisualizerMode::Wave => VisualizerMode::MirrorBars,
            VisualizerMode::MirrorBars => VisualizerMode::Pulse,
            VisualizerMode::Pulse => VisualizerMode::DynamicFrequency,
            VisualizerMode::DynamicFrequency => VisualizerMode::Off,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BarState {
    pub current: f64,
    pub peak: f64,
    pub peak_hold: u32,
    pub velocity: f64,
}

impl BarState {
    pub fn new() -> Self {
        BarState { current: 0.0, peak: 0.0, peak_hold: 0, velocity: 0.0 }
    }
}

pub struct Visualizer {
    pub mode: VisualizerMode,
    pub bar_states: Vec<BarState>,
    pub num_bars: usize,
    pub sensitivity: f64,
    pub pulse_value: f64,
    pub wave_buffer: Vec<f64>,
    frame_count: u64,
    // FFT state
    fft: Option<Arc<dyn Fft<f32>>>,
    fft_size: usize,
    hann_window: Vec<f32>,
    // Temporal smoothing for glava-style fluid motion
    prev_spectrum: Vec<f64>,
}

const NUM_BARS: usize = 32;
const DECAY_SPEED: f64 = 0.06;
const GRAVITY: f64 = 0.002;
const PEAK_HOLD_MAX: u32 = 8;
const PEAK_DECAY: f64 = 0.01;
const RISE_SPEED: f64 = 0.30;

impl Visualizer {
    pub fn new(mode: VisualizerMode) -> Self {
        let num = NUM_BARS;
        let default_fft = 1024usize;
        let hann_window: Vec<f32> = (0..default_fft)
            .map(|i| {
                let sin = (std::f32::consts::PI * i as f32 / (default_fft - 1) as f32).sin();
                sin * sin
            })
            .collect();
        Visualizer {
            mode,
            bar_states: vec![BarState::new(); num],
            num_bars: num,
            sensitivity: 1.0,
            pulse_value: 0.0,
            wave_buffer: Vec::new(),
            frame_count: 0,
            fft: None,
            fft_size: default_fft,
            hann_window,
            prev_spectrum: vec![0.0; num],
        }
    }

    pub fn with_sensitivity(mut self, sensitivity: f64) -> Self {
        self.sensitivity = sensitivity.clamp(0.5, 2.0);
        self
    }

    fn adaptive_fft_size(sample_rate: u32) -> usize {
        let target_ms = 50;
        let ideal = (sample_rate as f64 * target_ms as f64 / 1000.0) as usize;
        let power = (ideal.next_power_of_two()).clamp(512, 4096);
        power
    }

    fn ensure_fft_for_sample_rate(&mut self, sample_rate: u32) {
        let target = Self::adaptive_fft_size(sample_rate);
        if target == self.fft_size {
            return;
        }
        self.fft_size = target;
        self.hann_window = (0..target)
            .map(|i| {
                let sin = (std::f32::consts::PI * i as f32 / (target - 1) as f32).sin();
                sin * sin
            })
            .collect();
        self.fft = None;
        self.prev_spectrum = vec![0.0; self.num_bars];
    }

    pub fn update(
        &mut self,
        _elapsed: Duration,
        is_playing: bool,
        samples: Option<&[f32]>,
        sample_rate: u32,
        channels: u16,
    ) {
        if self.mode == VisualizerMode::Off {
            for s in &mut self.bar_states {
                s.current = 0.0;
                s.peak = 0.0;
                s.peak_hold = 0;
            }
            self.pulse_value = 0.0;
            self.wave_buffer.clear();
            return;
        }

        if !is_playing {
            for s in &mut self.bar_states {
                s.current = (s.current - DECAY_SPEED * 1.5).max(0.0);
                s.peak = (s.peak - PEAK_DECAY * 2.0).max(0.0);
                s.peak_hold = 0;
            }
            self.pulse_value = (self.pulse_value - DECAY_SPEED * 2.0).max(0.0);
            self.wave_buffer.clear();
            return;
        }

        self.frame_count += 1;

        // Use real audio data when available
        if let Some(samples) = samples {
            self.ensure_fft_for_sample_rate(sample_rate);
            let fft_size = self.fft_size;

            // Decimate to mono
            let mono_count = samples.len() / channels as usize;
            if mono_count >= 64 {
                let effective = mono_count.min(fft_size);
                let mut buf = vec![0.0f32; fft_size];
                if channels > 1 {
                    for i in 0..effective {
                        buf[i] = samples[i * channels as usize];
                    }
                } else {
                    for (i, &s) in samples.iter().enumerate() {
                        if i >= fft_size { break; }
                        buf[i] = s;
                    }
                }

                // Compute FFT spectrum
                let mut spectrum = self.compute_spectrum(&buf, sample_rate);

                // Temporal smoothing for glava-style fluid motion
                let smooth = 0.35;
                for (i, b) in spectrum.iter_mut().enumerate() {
                    if i < self.prev_spectrum.len() {
                        *b = *b * (1.0 - smooth) + self.prev_spectrum[i] * smooth;
                    }
                }
                self.prev_spectrum = spectrum.clone();

                // Update bar states from spectrum
                for (i, s) in self.bar_states.iter_mut().enumerate() {
                    let target = if i < spectrum.len() {
                        (spectrum[i] * self.sensitivity).min(1.0)
                    } else {
                        0.0
                    };

                    if target > s.current {
                        s.current += (target - s.current) * RISE_SPEED;
                        s.velocity = 0.0;
                    } else {
                        s.velocity += GRAVITY;
                        s.current = (s.current - DECAY_SPEED - s.velocity).max(0.0);
                    }
                    s.current = s.current.clamp(0.0, 1.0);

                    if s.current >= s.peak {
                        s.peak = s.current;
                        s.peak_hold = PEAK_HOLD_MAX;
                    } else {
                        if s.peak_hold > 0 {
                            s.peak_hold -= 1;
                        } else {
                            s.peak = (s.peak - PEAK_DECAY).max(0.0);
                        }
                    }
                }

                // Pulse from RMS energy
                let rms = (buf.iter().map(|s| s * s).sum::<f32>() / buf.len() as f32).sqrt() as f64;
                self.pulse_value = (rms * 10.0).clamp(0.02, 1.0);

                // Store raw waveform for Wave mode
                let wave_len = mono_count.min(2048);
                self.wave_buffer = samples[..wave_len * channels as usize]
                    .iter()
                    .step_by(channels as usize)
                    .map(|&s| ((s as f64) + 1.0) * 0.5)
                    .collect();
            } else {
                // Not enough samples yet
                for s in &mut self.bar_states {
                    s.current = (s.current - DECAY_SPEED).max(0.0);
                }
                self.pulse_value = (self.pulse_value - DECAY_SPEED).max(0.02);
            }
        } else {
            // No samples available (just started playing)
            for s in &mut self.bar_states {
                s.current = (s.current - DECAY_SPEED).max(0.0);
                s.peak = (s.peak - PEAK_DECAY).max(0.0);
                s.peak_hold = 0;
            }
            self.pulse_value = (self.pulse_value - DECAY_SPEED).max(0.02);
        }
    }

    fn compute_spectrum(&mut self, samples: &[f32], sample_rate: u32) -> Vec<f64> {
        if self.fft.is_none() {
            let mut planner = FftPlanner::new();
            let fft = planner.plan_fft_forward(self.fft_size);
            self.fft = Some(fft);
        }

        let mut buffer: Vec<Complex<f32>> = samples
            .iter()
            .enumerate()
            .map(|(i, &s)| Complex::new(s * self.hann_window[i], 0.0))
            .collect();

        let fft = self.fft.as_ref().unwrap();
        fft.process(&mut buffer);

        let half = self.fft_size / 2;
        let magnitudes: Vec<f64> = buffer[..half]
            .iter()
            .map(|c| (c.norm() as f64) / half as f64)
            .collect();

        self.freq_bins_to_bars(&magnitudes, sample_rate)
    }

    fn freq_bins_to_bars(&self, magnitudes: &[f64], sample_rate: u32) -> Vec<f64> {
        let num_bins = magnitudes.len();
        let nyquist = sample_rate as f64 / 2.0;
        let min_freq: f64 = 20.0;
        let max_freq: f64 = 20000.0;
        let num_bars = self.num_bars;

        let mut bars = vec![0.0; num_bars];

        for (bar, bar_val) in bars.iter_mut().enumerate().take(num_bars) {
            let bar_f = bar as f64;
            let n_f = num_bars as f64;

            let (low_freq, high_freq) = if self.mode == VisualizerMode::DynamicFrequency {
                let shift = (self.frame_count as f64 * 0.02).sin() * 0.5;
                let log_min = min_freq.ln();
                let log_max = max_freq.ln();
                let span = log_max - log_min;
                let center = log_min + ((bar_f + shift + n_f).rem_euclid(n_f) / n_f) * span;
                let bw = span / n_f * 1.5;
                ((center - bw * 0.5).exp(), (center + bw * 0.5).exp())
            } else {
                let log_min = min_freq.ln();
                let log_max = max_freq.ln();
                let span = log_max - log_min;
                let low = log_min + (bar_f / n_f) * span;
                let high = log_min + ((bar_f + 1.0) / n_f) * span;
                (low.exp(), high.exp())
            };

            let low_bin = (low_freq / nyquist * num_bins as f64) as usize;
            let high_bin = (high_freq / nyquist * num_bins as f64).min(num_bins as f64 - 1.0) as usize;

            if high_bin > low_bin {
                let sum: f64 = magnitudes[low_bin..=high_bin].iter().sum();
                *bar_val = sum / (high_bin - low_bin + 1) as f64;
            }
        }

        // Normalize and apply squaring for visual punch
        let max_bar = bars.iter().cloned().fold(0.0f64, f64::max);
        if max_bar > 0.0 {
            for b in &mut bars {
                *b = ((*b / max_bar) * 1.2).min(1.0);
            }
        }

        bars
    }

    pub fn bar_heights(&self) -> Vec<f64> {
        self.bar_states.iter().map(|s| s.current).collect()
    }

    pub fn peak_heights(&self) -> Vec<f64> {
        self.bar_states.iter().map(|s| s.peak).collect()
    }

    pub fn wave_points(&self, _secs: f64, width: usize) -> Vec<f64> {
        if self.wave_buffer.len() < 2 || width < 2 {
            // Fallback: flat line
            return vec![0.5; width];
        }

        let sample_count = self.wave_buffer.len();
        (0..width)
            .map(|x| {
                let idx = x as f64 / (width - 1).max(1) as f64 * (sample_count - 1) as f64;
                let i = idx as usize;
                let frac = idx.fract();
                if i + 1 < sample_count {
                    self.wave_buffer[i] * (1.0 - frac) + self.wave_buffer[i + 1] * frac
                } else {
                    self.wave_buffer[i.min(sample_count - 1)]
                }
            })
            .collect()
    }

}

impl Default for Visualizer {
    fn default() -> Self {
        Visualizer::new(VisualizerMode::Off)
    }
}

pub fn visualizer_color_themed(
    height: f64,
    low: (u8, u8, u8),
    mid: (u8, u8, u8),
    high: (u8, u8, u8),
) -> (u8, u8, u8) {
    let height = height.clamp(0.0, 1.0);
    if height < 0.35 {
        let t = height / 0.35;
        lerp_rgb(low, mid, t)
    } else if height < 0.65 {
        let t = (height - 0.35) / 0.30;
        lerp_rgb(mid, high, t)
    } else {
        let t = (height - 0.65) / 0.35;
        lerp_rgb(high, (255, 255, 255), t)
    }
}

fn lerp_rgb(a: (u8, u8, u8), b: (u8, u8, u8), t: f64) -> (u8, u8, u8) {
    (
        (a.0 as f64 + (b.0 as f64 - a.0 as f64) * t) as u8,
        (a.1 as f64 + (b.1 as f64 - a.1 as f64) * t) as u8,
        (a.2 as f64 + (b.2 as f64 - a.2 as f64) * t) as u8,
    )
}
