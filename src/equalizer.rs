use std::f64::consts::PI;

pub const EQ_BANDS: &[(f64, &str)] = &[
    (32.0, "32"), (64.0, "64"), (125.0, "125"), (250.0, "250"),
    (500.0, "500"), (1000.0, "1k"), (2000.0, "2k"), (4000.0, "4k"),
    (8000.0, "8k"), (16000.0, "16k"),
];
pub const BAND_COUNT: usize = 10;

#[derive(Clone)]
struct Biquad {
    b0: f64, b1: f64, b2: f64,
    a1: f64, a2: f64,
    x1: f64, x2: f64,
    y1: f64, y2: f64,
}

impl Biquad {
    fn new() -> Self {
        Biquad { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0 }
    }

    fn peaking_eq(freq: f64, sample_rate: f64, gain_db: f64, q: f64) -> Self {
        let w0 = 2.0 * PI * freq / sample_rate;
        let alpha = w0.sin() / (2.0 * q);
        let a = 10.0_f64.powf(gain_db / 40.0);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * w0.cos();
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * w0.cos();
        let a2 = 1.0 - alpha / a;

        Biquad {
            b0: b0 / a0, b1: b1 / a0, b2: b2 / a0,
            a1: a1 / a0, a2: a2 / a0,
            x1: 0.0, x2: 0.0, y1: 0.0, y2: 0.0,
        }
    }

    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.b1 * self.x1 + self.b2 * self.x2
            - self.a1 * self.y1 - self.a2 * self.y2;
        self.x2 = self.x1;
        self.x1 = x;
        self.y2 = self.y1;
        self.y1 = y;
        y
    }

    fn reset(&mut self) {
        self.x1 = 0.0; self.x2 = 0.0;
        self.y1 = 0.0; self.y2 = 0.0;
    }
}

#[derive(Clone)]
pub struct Equalizer {
    bands: [Biquad; BAND_COUNT],
    gains: [f64; BAND_COUNT],
    sample_rate: f64,
    enabled: bool,
}

impl Equalizer {
    pub fn new(sample_rate: f64) -> Self {
        let mut eq = Equalizer {
            bands: [Biquad::new(), Biquad::new(), Biquad::new(), Biquad::new(),
                    Biquad::new(), Biquad::new(), Biquad::new(), Biquad::new(),
                    Biquad::new(), Biquad::new()],
            gains: [0.0; BAND_COUNT],
            sample_rate,
            enabled: false,
        };
        eq.recalc();
        eq
    }

    pub fn set_sample_rate(&mut self, sr: f64) {
        if (self.sample_rate - sr).abs() > 1.0 {
            self.sample_rate = sr;
            self.recalc();
        }
    }

    pub fn set_gain(&mut self, band: usize, gain_db: f64) {
        if band < BAND_COUNT {
            self.gains[band] = gain_db.clamp(-12.0, 12.0);
            self.recalc();
        }
    }

    pub fn get_gain(&self, band: usize) -> f64 { self.gains.get(band).copied().unwrap_or(0.0) }

    pub fn set_enabled(&mut self, enabled: bool) { self.enabled = enabled; }
    pub fn is_enabled(&self) -> bool { self.enabled }
    pub fn toggle(&mut self) { self.enabled = !self.enabled; }

    pub fn reset(&mut self) {
        self.gains = [0.0; BAND_COUNT];
        self.recalc();
    }

    pub fn process_sample(&mut self, sample: f32) -> f32 {
        if !self.enabled { return sample; }
        let mut x = sample as f64;
        for band in &mut self.bands {
            x = band.process(x);
        }
        x.clamp(-1.0, 1.0) as f32
    }

    pub fn process_samples(&mut self, samples: &mut [f32]) {
        if !self.enabled { return; }
        for s in samples {
            *s = self.process_sample(*s);
        }
    }

    fn recalc(&mut self) {
        let sr = self.sample_rate.max(1.0);
        let q = 1.0;
        for (i, (freq, _)) in EQ_BANDS.iter().enumerate() {
            self.bands[i] = Biquad::peaking_eq(*freq, sr, self.gains[i], q);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_eq_default_flat() {
        let eq = Equalizer::new(44100.0);
        assert!(!eq.is_enabled());
        for i in 0..BAND_COUNT {
            assert!((eq.get_gain(i)).abs() < 0.001);
        }
    }

    #[test]
    fn test_eq_set_gain_clamp() {
        let mut eq = Equalizer::new(44100.0);
        eq.set_gain(0, 20.0);
        assert!((eq.get_gain(0) - 12.0).abs() < 0.001);
        eq.set_gain(0, -20.0);
        assert!((eq.get_gain(0) - (-12.0)).abs() < 0.001);
    }

    #[test]
    fn test_eq_process_sample_passthrough() {
        let mut eq = Equalizer::new(44100.0);
        eq.set_enabled(false);
        let out = eq.process_sample(0.5);
        assert!((out - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_eq_reset() {
        let mut eq = Equalizer::new(44100.0);
        eq.set_gain(0, 6.0);
        eq.reset();
        for i in 0..BAND_COUNT {
            assert!((eq.get_gain(i)).abs() < 0.001);
        }
    }

    #[test]
    fn test_eq_band_count_matches() {
        assert_eq!(EQ_BANDS.len(), BAND_COUNT);
    }
}
