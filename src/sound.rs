use std::sync::{
    atomic::{AtomicU64, Ordering},
    mpsc::{self, Receiver, SyncSender},
    Arc,
};
use std::time::{Duration, Instant};

const RATE: u32 = 44_100;

#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub volume: u8,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            volume: 25,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cue {
    Click,
    Switch,
    Screen,
    Knob(u8),
    Slider(u8),
}

fn asset(cue: Cue) -> &'static [u8] {
    match cue {
        Cue::Click => include_bytes!("../assets/ui-sounds/click_003.wav"),
        Cue::Switch => include_bytes!("../assets/ui-sounds/glass_002.wav"),
        Cue::Screen => include_bytes!("../assets/ui-sounds/click_001.wav"),
        Cue::Knob(_) | Cue::Slider(_) => {
            unreachable!("Continuous controls use synthesized effects")
        }
    }
}

// The supplied slider pop, with a sine sweep, low-pass filter and stereo pan.
fn slider_pop(value: u8) -> Vec<[f32; 2]> {
    let t = value.min(100) as f32 / 100.;
    let base = 320. + 120. * t;
    let pan = (t - 0.5) * 0.6;
    let angle = (pan + 1.) * std::f32::consts::FRAC_PI_4;
    let (left, right) = (angle.cos(), angle.sin());
    let omega = 2. * std::f32::consts::PI * (base * 3.) / RATE as f32;
    let alpha = omega.sin() / (2. * 0.5);
    let a0 = 1. + alpha;
    let b0 = (1. - omega.cos()) * 0.5 / a0;
    let b1 = 2. * b0;
    let b2 = b0;
    let a1 = -2. * omega.cos() / a0;
    let a2 = (1. - alpha) / a0;
    let (mut x1, mut x2, mut y1, mut y2) = (0., 0., 0., 0.);
    let mut phase = 0.;
    let count = (RATE as f32 * 0.070) as usize;
    (0..count)
        .map(|i| {
            let time = i as f32 / RATE as f32;
            let freq = base * 1.9_f32.powf((time / 0.042).min(1.));
            phase += 2. * std::f32::consts::PI * freq / RATE as f32;
            let x = phase.sin();
            let y = b0 * x + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2;
            x2 = x1;
            x1 = x;
            y2 = y1;
            y1 = y;
            let gain = 10.
                * if time < 0.005 {
                    0.0001 * 800.0_f32.powf(time / 0.005)
                } else {
                    0.08 * (0.0001_f32 / 0.08).powf((time - 0.005) / 0.065)
                };
            [y * gain * left, y * gain * right]
        })
        .collect()
}

// Band-pass noise and a short sine tone, following the supplied detent code.
fn knob_detent(value: u8) -> Vec<[f32; 2]> {
    let t = value.min(100) as f32 / 100.;
    let angle = (1. + (t - 0.5) * 0.4) * std::f32::consts::FRAC_PI_4;
    let (left, right) = (angle.cos(), angle.sin());
    let omega = 2. * std::f32::consts::PI * (2500. + t * 500.) / RATE as f32;
    let alpha = omega.sin() / 10.;
    let a0 = 1. + alpha;
    let b0 = alpha / a0;
    let a1 = -2. * omega.cos() / a0;
    let a2 = (1. - alpha) / a0;
    let (mut x1, mut x2, mut y1, mut y2) = (0., 0., 0., 0.);
    let mut random = 0x9e37_79b9_u32 ^ value as u32;
    let envelope = |time: f32, attack: f32, end: f32, peak: f32| {
        if time < attack {
            0.0001 * (peak / 0.0001).powf(time / attack)
        } else {
            peak * (0.0001 / peak).powf(((time - attack) / (end - attack)).min(1.))
        }
    };
    (0..(RATE as f32 * 0.030) as usize)
        .map(|i| {
            let time = i as f32 / RATE as f32;
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            let x = random as f32 / u32::MAX as f32 * 2. - 1.;
            let y = b0 * (x - x2) - a1 * y1 - a2 * y2;
            x2 = x1;
            x1 = x;
            y2 = y1;
            y1 = y;
            let noise = y * envelope(time, 0.001, 0.018, 0.18);
            let tone = (2. * std::f32::consts::PI * (1800. + t * 400.) * time).sin()
                * envelope(time, 0.002, 0.025, 0.08);
            let sample = noise + tone;
            [sample * left, sample * right]
        })
        .collect()
}

pub fn detent_step(value: f32, min: f32, max: f32) -> i32 {
    if max <= min {
        return 0;
    }
    (((value - min) / (max - min)).clamp(0., 1.) * 20.).round() as i32
}

// Decode the bundled PCM effects. No audio is sent to either mixer.
fn decode(bytes: &[u8]) -> Option<Vec<[f32; 2]>> {
    fn u16_at(b: &[u8], i: usize) -> Option<u16> {
        Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?))
    }
    fn u32_at(b: &[u8], i: usize) -> Option<u32> {
        Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?))
    }
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let (mut fmt, mut data) = (None, None);
    let mut pos = 12usize;
    while pos.checked_add(8)? <= bytes.len() {
        let tag = bytes.get(pos..pos + 4)?;
        let len = u32_at(bytes, pos + 4)? as usize;
        let end = (pos + 8).checked_add(len)?;
        let chunk = bytes.get(pos + 8..end)?;
        if tag == b"fmt " {
            fmt = Some(chunk);
        }
        if tag == b"data" {
            data = Some(chunk);
        }
        pos = end.checked_add(len & 1)?;
    }
    let fmt = fmt?;
    let channels = u16_at(fmt, 2)? as usize;
    if u16_at(fmt, 0)? != 1
        || !(1..=2).contains(&channels)
        || u32_at(fmt, 4)? != RATE
        || u16_at(fmt, 14)? != 16
    {
        return None;
    }
    let data = data?;
    if data.len() % (channels * 2) != 0 {
        return None;
    }
    Some(
        data.chunks_exact(channels * 2)
            .map(|frame| {
                let sample = |i| i16::from_le_bytes([frame[i], frame[i + 1]]) as f32 / 32768.;
                [sample(0), sample(if channels == 2 { 2 } else { 0 })]
            })
            .collect(),
    )
}

struct Request {
    cue: Cue,
    gain: f32,
    epoch: u64,
}
pub struct Player {
    tx: SyncSender<Request>,
    epoch: Arc<AtomicU64>,
    last_slider: Option<Instant>,
}
impl Player {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::sync_channel(2);
        let epoch = Arc::new(AtomicU64::new(0));
        let worker_epoch = epoch.clone();
        std::thread::spawn(move || worker(rx, worker_epoch));
        Self {
            tx,
            epoch,
            last_slider: None,
        }
    }
    pub fn play(&mut self, cue: Cue, settings: Settings) {
        if !settings.enabled || settings.volume == 0 {
            return;
        }
        let last = match cue {
            Cue::Slider(_) => Some(&mut self.last_slider),
            _ => None,
        };
        if let Some(last) = last {
            let now = Instant::now();
            if last.is_some_and(|t| now.duration_since(t) < Duration::from_millis(40)) {
                return;
            }
            *last = Some(now);
        }
        let _ = self.tx.try_send(Request {
            cue,
            gain: settings.volume.min(100) as f32 / 100.,
            epoch: self.epoch.load(Ordering::Relaxed),
        });
    }
    pub fn cancel(&self) {
        self.epoch.fetch_add(1, Ordering::Relaxed);
    }
}

fn worker(rx: Receiver<Request>, epoch: Arc<AtomicU64>) {
    let _com = crate::wasapi::ComApartment::enter();
    let cues = [Cue::Click, Cue::Switch, Cue::Screen];
    let clips: Vec<_> = cues
        .iter()
        .map(|&c| decode(asset(c)).unwrap_or_default())
        .collect();
    let mut output: Option<crate::wasapi::Playback> = None;
    let mut current: Option<(Vec<[f32; 2]>, usize, f32, u64)> = None;
    let mut idle = Instant::now();
    loop {
        let request = if output.is_none() {
            match rx.recv() {
                Ok(r) => Some(r),
                Err(_) => break,
            }
        } else {
            match rx.try_recv() {
                Ok(r) => Some(r),
                Err(mpsc::TryRecvError::Disconnected) => break,
                Err(mpsc::TryRecvError::Empty) => None,
            }
        };
        if let Some(r) = request {
            if r.epoch == epoch.load(Ordering::Relaxed) {
                if output.is_none() {
                    output = crate::wasapi::Playback::open(
                        -1,
                        crate::audio::Options {
                            driver: 0,
                            rate: RATE,
                            buffer_ms: 10,
                        },
                    )
                    .ok();
                }
                if output.is_some() {
                    let clip = match r.cue {
                        Cue::Slider(v) => slider_pop(v),
                        Cue::Knob(v) => knob_detent(v),
                        _ => cues
                            .iter()
                            .position(|&c| c == r.cue)
                            .map(|i| clips[i].clone())
                            .unwrap_or_default(),
                    };
                    current = Some((clip, 0, r.gain, r.epoch));
                    idle = Instant::now();
                }
            }
        }
        if let Some(out) = output.as_mut() {
            if current
                .as_ref()
                .is_some_and(|(_, _, _, e)| *e != epoch.load(Ordering::Relaxed))
            {
                current = None;
            }
            match out.available() {
                Ok(n) if n > 0 => {
                    // Bound each write so cancellation and new clicks remain responsive.
                    let mut frames = vec![[0.; 2]; n.min(441)];
                    if let Some((clip, cursor, gain, _)) = current.as_mut() {
                        for frame in &mut frames {
                            if let Some(x) = clip.get(*cursor) {
                                *frame = [x[0] * *gain, x[1] * *gain];
                                *cursor += 1;
                            }
                        }
                        if *cursor >= clip.len() {
                            current = None;
                            idle = Instant::now();
                        }
                    }
                    if out.write(&frames).is_err() {
                        output = None;
                        current = None;
                    }
                }
                Err(_) => {
                    output = None;
                    current = None;
                }
                _ => {}
            }
            if current.is_none() && idle.elapsed() > Duration::from_secs(2) {
                output = None;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn all_bundled_cues_are_valid_and_quiet_when_scaled() {
        for cue in [Cue::Click, Cue::Switch, Cue::Screen] {
            let frames = decode(asset(cue)).unwrap();
            assert!(!frames.is_empty() && frames.len() < RATE as usize / 4);
            assert!(frames
                .iter()
                .flatten()
                .all(|x| x.is_finite() && x.abs() * 0.25 <= 0.25));
        }
    }
    #[test]
    fn slider_pop_is_bounded_and_position_dependent() {
        for value in [0, 50, 100] {
            let frames = slider_pop(value);
            assert_eq!(frames.len(), (RATE as f32 * 0.07) as usize);
            assert!(frames
                .iter()
                .flatten()
                .all(|x| x.is_finite() && x.abs() < 0.81));
        }
        assert_ne!(slider_pop(0), slider_pop(100));
    }
    #[test]
    fn detents_are_bounded_and_use_twenty_steps() {
        assert_eq!(detent_step(-10., 0., 100.), 0);
        assert_eq!(detent_step(2.4, 0., 100.), 0);
        assert_eq!(detent_step(2.6, 0., 100.), 1);
        assert_eq!(detent_step(100., 0., 100.), 20);
        for value in [0, 50, 100] {
            let frames = knob_detent(value);
            assert_eq!(frames.len(), (RATE as f32 * 0.03) as usize);
            assert!(frames
                .iter()
                .flatten()
                .all(|x| x.is_finite() && x.abs() < 1.));
        }
        assert_ne!(knob_detent(0), knob_detent(100));
    }
    #[test]
    fn malformed_waves_are_rejected() {
        assert!(decode(b"RIFF").is_none());
        assert!(decode(b"RIFF\x00\x00\x00\x00WAVEdata\xff\xff\xff\xff").is_none());
    }
    #[test]
    #[ignore = "Plays a quiet UI click on the default Windows output"]
    fn wasapi_ui_sound_smoke() {
        let _com = crate::wasapi::ComApartment::enter();
        let mut output = crate::wasapi::Playback::open(
            -1,
            crate::audio::Options {
                driver: 0,
                rate: RATE,
                buffer_ms: 10,
            },
        )
        .expect("Default Windows playback endpoint unavailable");
        let mut frames = decode(asset(Cue::Click)).unwrap();
        for frame in &mut frames {
            for x in frame {
                *x *= 0.05;
            }
        }
        let mut pos = 0;
        let deadline = Instant::now() + Duration::from_secs(2);
        while pos < frames.len() && Instant::now() < deadline {
            let n = output.available().unwrap().min(frames.len() - pos).min(441);
            if n > 0 {
                output.write(&frames[pos..pos + n]).unwrap();
                pos += n;
            } else {
                std::thread::sleep(Duration::from_millis(2));
            }
        }
        assert_eq!(pos, frames.len());
        std::thread::sleep(Duration::from_millis(40));
    }
}
