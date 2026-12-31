const UPDATE_SAMPLES: u8 = 16;

/// Static hard-knee transfer curve. All values are in dBFS or dB.
fn reduction_db(level_db: f32, threshold_db: f32, ratio: f32) -> f32 {
    let ratio = ratio.clamp(1.0, 20.0);
    if level_db <= threshold_db || ratio == 1.0 {
        0.0
    } else {
        (threshold_db - level_db) * (1.0 - 1.0 / ratio)
    }
}

pub struct CompressorCoeffs {
    attack: f32,
    release: f32,
    gr_attack: f32,
    gr_release: f32,
}

impl CompressorCoeffs {
    pub fn new(rate: u32) -> Self {
        let rate = rate as f32;
        let coefficient = |seconds: f32, samples: f32| 1.0 - (-samples / (rate * seconds)).exp();
        Self {
            attack: coefficient(0.008, 1.0),
            release: coefficient(0.080, 1.0),
            gr_attack: coefficient(0.008, UPDATE_SAMPLES as f32),
            gr_release: coefficient(0.080, UPDATE_SAMPLES as f32),
        }
    }
}

pub struct Compressor {
    envelope: f32,
    reduction: f32,
    gain: f32,
    gain_step: f32,
    remaining: u8,
}

impl Default for Compressor {
    fn default() -> Self {
        Self {
            envelope: 0.0,
            reduction: 0.0,
            gain: 1.0,
            gain_step: 0.0,
            remaining: 0,
        }
    }
}

impl Compressor {
    /// Stereo-linked peak detector. Makeup is supplied independently and is never automatic.
    pub fn process(
        &mut self,
        mut x: [f32; 2],
        enabled: bool,
        threshold: f32,
        ratio: f32,
        makeup_linear: f32,
        c: &CompressorCoeffs,
    ) -> [f32; 2] {
        if !enabled {
            *self = Self::default();
            return x;
        }
        if ratio <= 1.0 {
            *self = Self::default();
            return [x[0] * makeup_linear, x[1] * makeup_linear];
        }
        let peak = x[0].abs().max(x[1].abs());
        let k = if peak > self.envelope {
            c.attack
        } else {
            c.release
        };
        self.envelope += k * (peak - self.envelope);
        if self.remaining == 0 {
            let level_db = 20.0 * self.envelope.max(1.0e-12).log10();
            let target = reduction_db(level_db, threshold.clamp(-60.0, 0.0), ratio);
            let k = if target < self.reduction {
                c.gr_attack
            } else {
                c.gr_release
            };
            self.reduction += k * (target - self.reduction);
            let target_gain = 10.0_f32.powf(self.reduction / 20.0);
            self.gain_step = (target_gain - self.gain) / UPDATE_SAMPLES as f32;
            self.remaining = UPDATE_SAMPLES;
        }
        self.gain += self.gain_step;
        self.remaining -= 1;
        // Makeup follows the smoothed gain reduction, even below threshold.
        let gain = self.gain * makeup_linear;
        x[0] *= gain;
        x[1] *= gain;
        x
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settled(input_db: f32, threshold: f32, ratio: f32, makeup: f32) -> f32 {
        let mut comp = Compressor::default();
        let c = CompressorCoeffs::new(48000);
        let x = 10.0_f32.powf(input_db / 20.0);
        let m = 10.0_f32.powf(makeup / 20.0);
        let mut y = [0.0; 2];
        for _ in 0..192000 {
            y = comp.process([x, -x * 0.5], true, threshold, ratio, m, &c);
        }
        assert!((y[1] + y[0] * 0.5).abs() < 1e-6);
        20.0 * y[0].abs().log10()
    }

    #[test]
    fn requested_reference_values() {
        for (input, expected) in [(-50., -44.), (-24., -18.), (-12., -12.), (0., -9.)] {
            assert!((settled(input, -20., 4., 6.) - expected).abs() < 0.01);
        }
    }
    #[test]
    fn threshold_only_reduces_and_unity_ratio_ignores_threshold() {
        assert!(settled(-12., -40., 4., 0.) < settled(-12., -20., 4., 0.));
        for threshold in [-60., -20., 0.] {
            assert!((settled(-12., threshold, 1., 0.) + 12.).abs() < 0.001);
        }
    }
    #[test]
    fn makeup_always_applies_when_enabled_and_bypass_is_exact() {
        let c = CompressorCoeffs::new(48000);
        let mut comp = Compressor::default();
        let m = 10.0_f32.powf(24. / 20.);
        let x = [0.2, -0.3];
        let y = comp.process(x, true, 0., 4., m, &c);
        assert!((y[0] - x[0] * m).abs() < 1e-6);
        assert_eq!(comp.process(x, false, -60., 20., m, &c), x);
    }
    #[test]
    fn gain_reduction_is_smoothed_and_releases() {
        let c = CompressorCoeffs::new(48000);
        let mut comp = Compressor::default();
        let first = comp.process([1.; 2], true, -20., 4., 1., &c)[0];
        assert!(first > 0.9);
        for _ in 0..48000 {
            comp.process([1.; 2], true, -20., 4., 1., &c);
        }
        let reduced = comp.gain;
        assert!(reduced < 0.3);
        for _ in 0..96000 {
            comp.process([0.; 2], true, -20., 4., 1., &c);
        }
        assert!(comp.gain > 0.99);
    }
}
