use std::collections::VecDeque;
use std::ffi::c_void;
use std::ptr::null_mut;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use std::thread;
use std::time::Duration;

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Options {
    // 0 = WASAPI shared, 1 = WASAPI exclusive, 2 = WinMM
    pub driver: u8,
    pub rate: u32,
    pub buffer_ms: u32,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            driver: 0,
            rate: 48000,
            buffer_ms: 40,
        }
    }
}

pub struct FrameQueue {
    frames: VecDeque<[f32; 2]>,
    rate: u32,
    phase: f32,
    primed: bool,
}
impl FrameQueue {
    pub fn new(rate: u32) -> Self {
        Self {
            frames: VecDeque::with_capacity(rate as usize / 4),
            rate,
            phase: 0.,
            primed: false,
        }
    }
    pub fn push(&mut self, frame: [f32; 2]) {
        if self.frames.len() >= self.rate as usize / 5 {
            self.frames.pop_front();
            self.phase = 0.;
        }
        self.frames.push_back(frame);
    }
    pub fn sample(&mut self, output_rate: u32) -> [f32; 2] {
        if self.frames.len() < 2 {
            self.primed = false;
            self.phase = 0.;
            return [0.; 2];
        }
        if !self.primed {
            if self.frames.len() < self.rate as usize / 50 {
                return [0.; 2];
            }
            self.primed = true;
        }
        let a = self.frames[0];
        let b = self.frames[1];
        let t = self.phase;
        let correction = ((self.frames.len() as f32 - self.rate as f32 * 0.025) / self.rate as f32
            * 0.12)
            .clamp(-0.005, 0.005);
        self.phase += self.rate as f32 / output_rate as f32 * (1. + correction);
        while self.phase >= 1. && self.frames.len() > 1 {
            self.frames.pop_front();
            self.phase -= 1.;
        }
        self.phase = self.phase.min(0.999);
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    }
}

#[repr(C, packed(1))]
struct Format {
    tag: u16,
    channels: u16,
    rate: u32,
    bytes: u32,
    align: u16,
    bits: u16,
    extra: u16,
}
#[repr(C)]
struct Header {
    data: *mut i8,
    len: u32,
    recorded: u32,
    user: usize,
    flags: u32,
    loops: u32,
    next: *mut Header,
    reserved: usize,
}
#[repr(C)]
struct InCaps {
    mid: u16,
    pid: u16,
    ver: u32,
    name: [u16; 32],
    formats: u32,
    channels: u16,
    reserved: u16,
}
#[repr(C)]
struct OutCaps {
    mid: u16,
    pid: u16,
    ver: u32,
    name: [u16; 32],
    formats: u32,
    channels: u16,
    reserved: u16,
    support: u32,
}
type Handle = *mut c_void;
#[link(name = "winmm")]
extern "system" {
    fn waveInGetNumDevs() -> u32;
    fn waveOutGetNumDevs() -> u32;
    fn waveInGetDevCapsW(id: usize, caps: *mut InCaps, size: u32) -> u32;
    fn waveOutGetDevCapsW(id: usize, caps: *mut OutCaps, size: u32) -> u32;
    fn waveInOpen(
        h: *mut Handle,
        id: u32,
        fmt: *const Format,
        callback: usize,
        inst: usize,
        flags: u32,
    ) -> u32;
    fn waveOutOpen(
        h: *mut Handle,
        id: u32,
        fmt: *const Format,
        callback: usize,
        inst: usize,
        flags: u32,
    ) -> u32;
    fn waveInPrepareHeader(h: Handle, p: *mut Header, n: u32) -> u32;
    fn waveInUnprepareHeader(h: Handle, p: *mut Header, n: u32) -> u32;
    fn waveInAddBuffer(h: Handle, p: *mut Header, n: u32) -> u32;
    fn waveInStart(h: Handle) -> u32;
    fn waveInReset(h: Handle) -> u32;
    fn waveInClose(h: Handle) -> u32;
    fn waveOutPrepareHeader(h: Handle, p: *mut Header, n: u32) -> u32;
    fn waveOutUnprepareHeader(h: Handle, p: *mut Header, n: u32) -> u32;
    fn waveOutWrite(h: Handle, p: *mut Header, n: u32) -> u32;
    fn waveOutReset(h: Handle) -> u32;
    fn waveOutClose(h: Handle) -> u32;
}
fn wide_name(a: &[u16]) -> String {
    String::from_utf16_lossy(&a[..a.iter().position(|&x| x == 0).unwrap_or(a.len())])
}
pub fn devices(input: bool) -> Vec<(i32, String)> {
    let mut v = vec![(-1, "Устройство Windows по умолчанию".into())];
    unsafe {
        let n = if input {
            waveInGetNumDevs()
        } else {
            waveOutGetNumDevs()
        };
        for i in 0..n {
            if input {
                let mut c: InCaps = std::mem::zeroed();
                if waveInGetDevCapsW(i as usize, &mut c, std::mem::size_of::<InCaps>() as u32) == 0
                {
                    v.push((i as i32, wide_name(&c.name)));
                }
            } else {
                let mut c: OutCaps = std::mem::zeroed();
                if waveOutGetDevCapsW(i as usize, &mut c, std::mem::size_of::<OutCaps>() as u32)
                    == 0
                {
                    v.push((i as i32, wide_name(&c.name)));
                }
            }
        }
    }
    v
}

#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Params {
    pub enabled: bool,
    pub mute: bool,
    pub gate: bool,
    pub eq: bool,
    pub comp: bool,
    pub volume: f32,
    pub threshold: f32,
    pub bass: f32,
    pub mid: f32,
    pub treble: f32,
    pub comp_threshold: f32,
    pub ratio: f32,
    pub makeup: f32,
}
impl Default for Params {
    fn default() -> Self {
        Self {
            enabled: true,
            mute: false,
            gate: false,
            eq: false,
            comp: false,
            volume: 100.,
            threshold: -40.,
            bass: 0.,
            mid: 0.,
            treble: 0.,
            comp_threshold: -24.,
            ratio: 4.,
            makeup: 0.,
        }
    }
}
#[derive(Clone)]
pub struct Route {
    pub source: SourceKind,
    pub device: i32,
    pub loopback: i32,
    pub process_id: u32,
    pub process_name: String,
    pub params: Params,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SourceKind {
    #[default]
    Device,
    Loopback,
    Application,
    Network,
}
pub struct Shared {
    pub params: Mutex<[Params; 8]>,
    pub master: Mutex<f32>,
    pub status: Mutex<String>,
    pub peaks: [std::sync::atomic::AtomicU32; 8],
    pub peak: std::sync::atomic::AtomicU32,
    pub net: Arc<crate::net::Audio>,
}
impl Shared {
    pub fn new() -> Self {
        Self::with_net(Arc::new(crate::net::Audio::new()))
    }
    pub fn with_net(net: Arc<crate::net::Audio>) -> Self {
        Self {
            params: Mutex::new([Params::default(); 8]),
            master: Mutex::new(100.),
            status: Mutex::new("Выберите устройства и нажмите «Запустить».".into()),
            peaks: std::array::from_fn(|_| std::sync::atomic::AtomicU32::new(0)),
            peak: std::sync::atomic::AtomicU32::new(0),
            net,
        }
    }
}
fn unsafe_flags(h: &Header) -> u32 {
    unsafe { std::ptr::read_volatile(std::ptr::addr_of!(h.flags)) }
}
const HDR: u32 = std::mem::size_of::<Header>() as u32;
struct Buffer {
    hdr: Box<Header>,
    data: Box<[i16]>,
}
impl Buffer {
    fn new(frames: usize, channels: usize) -> Self {
        let mut data = vec![0i16; frames * channels].into_boxed_slice();
        let hdr = Box::new(Header {
            data: data.as_mut_ptr() as *mut i8,
            len: (data.len() * 2) as u32,
            recorded: 0,
            user: 0,
            flags: 0,
            loops: 0,
            next: null_mut(),
            reserved: 0,
        });
        Self { hdr, data }
    }
}
fn format(rate: u32, ch: u16) -> Format {
    Format {
        tag: 1,
        channels: ch,
        rate,
        bytes: rate * ch as u32 * 2,
        align: ch * 2,
        bits: 16,
        extra: 0,
    }
}
struct Capture {
    h: Handle,
    buffers: Vec<Buffer>,
    rate: u32,
    ch: usize,
    queue: VecDeque<[f32; 2]>,
    phase: f32,
    primed: bool,
}
impl Capture {
    fn open(id: i32, opts: Options) -> Result<Self, String> {
        unsafe {
            let mut h = null_mut();
            let mut selected = None;
            for (rate, ch) in [(opts.rate, 2), (opts.rate, 1)] {
                if waveInOpen(&mut h, id as u32, &format(rate, ch), 0, 0, 0) == 0 {
                    selected = Some((rate, ch as usize));
                    break;
                }
            }
            let (rate, ch) =
                selected.ok_or_else(|| format!("Не удалось открыть вход {id} (PCM 16 бит)"))?;
            let mut s = Self {
                h,
                buffers: Vec::new(),
                rate,
                ch,
                queue: VecDeque::with_capacity(rate as usize / 4),
                phase: 0.,
                primed: false,
            };
            for _ in 0..4 {
                let mut b = Buffer::new(
                    (rate as usize * opts.buffer_ms.max(4) as usize / 4000).max(1),
                    ch,
                );
                let p = &mut *b.hdr as *mut Header;
                if waveInPrepareHeader(h, p, HDR) != 0 {
                    return Err("Ошибка подготовки входного буфера".into());
                }
                s.buffers.push(b);
                let p = &mut *s.buffers.last_mut().unwrap().hdr as *mut Header;
                if waveInAddBuffer(h, p, HDR) != 0 {
                    return Err("Ошибка очереди входа".into());
                }
            }
            if waveInStart(h) != 0 {
                return Err("Ошибка запуска входа".into());
            }
            Ok(s)
        }
    }
    fn poll(&mut self) -> Result<(), String> {
        unsafe {
            for b in &mut self.buffers {
                if unsafe_flags(&b.hdr) & 1 == 0 {
                    continue;
                }
                let recorded = std::ptr::read_volatile(std::ptr::addr_of!(b.hdr.recorded));
                let n = (recorded as usize / 2).min(b.data.len());
                for f in b.data[..n].chunks_exact(self.ch) {
                    let l = f[0] as f32 / 32768.;
                    let r = if self.ch == 2 {
                        f[1] as f32 / 32768.
                    } else {
                        l
                    };
                    if self.queue.len() >= self.rate as usize / 5 {
                        self.queue.pop_front();
                        self.phase = 0.;
                    }
                    self.queue.push_back([l, r]);
                }
                b.hdr.recorded = 0;
                if waveInAddBuffer(self.h, &mut *b.hdr, HDR) != 0 {
                    return Err("Потерян вход или не удалось вернуть буфер".into());
                }
            }
            Ok(())
        }
    }
    fn sample(&mut self, rate: u32) -> [f32; 2] {
        if self.queue.len() < 2 {
            self.primed = false;
            self.phase = 0.;
            return [0.; 2];
        }
        if !self.primed {
            if self.queue.len() < self.rate as usize / 50 {
                return [0.; 2];
            }
            self.primed = true;
        }
        let a = self.queue[0];
        let b = self.queue[1];
        let t = self.phase;
        // Correct small differences between independent device clocks.
        let correction = ((self.queue.len() as f32 - self.rate as f32 * 0.025) / self.rate as f32
            * 0.12)
            .clamp(-0.005, 0.005);
        self.phase += self.rate as f32 / rate as f32 * (1. + correction);
        while self.phase >= 1. && self.queue.len() > 1 {
            self.queue.pop_front();
            self.phase -= 1.;
        }
        self.phase = self.phase.min(0.999);
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]
    }
}
impl Drop for Capture {
    fn drop(&mut self) {
        unsafe {
            waveInReset(self.h);
            for b in &mut self.buffers {
                waveInUnprepareHeader(self.h, &mut *b.hdr, HDR);
            }
            waveInClose(self.h);
        }
    }
}
struct Playback {
    h: Handle,
    buffers: Vec<Buffer>,
    rate: u32,
}
impl Playback {
    fn open(id: i32, opts: Options) -> Result<Self, String> {
        unsafe {
            let mut h = null_mut();
            let mut selected = None;
            for rate in [opts.rate] {
                if waveOutOpen(&mut h, id as u32, &format(rate, 2), 0, 0, 0) == 0 {
                    selected = Some(rate);
                    break;
                }
            }
            let rate = selected
                .ok_or_else(|| format!("Не удалось открыть выход {id} (стерео PCM 16 бит)"))?;
            let mut s = Self {
                h,
                buffers: Vec::new(),
                rate,
            };
            for _ in 0..4 {
                let mut b = Buffer::new(
                    (rate as usize * opts.buffer_ms.max(4) as usize / 4000).max(1),
                    2,
                );
                if waveOutPrepareHeader(h, &mut *b.hdr, HDR) != 0 {
                    return Err("Ошибка подготовки выхода".into());
                }
                s.buffers.push(b);
            }
            Ok(s)
        }
    }
    fn ready(b: &Buffer) -> bool {
        unsafe_flags(&b.hdr) & 0x10 == 0 || unsafe_flags(&b.hdr) & 1 != 0
    }
}
impl Drop for Playback {
    fn drop(&mut self) {
        unsafe {
            waveOutReset(self.h);
            for b in &mut self.buffers {
                waveOutUnprepareHeader(self.h, &mut *b.hdr, HDR);
            }
            waveOutClose(self.h);
        }
    }
}

struct Dsp {
    low: [f32; 2],
    highlow: [f32; 2],
    env: f32,
    gain: f32,
    compressor: crate::compressor::Compressor,
}
impl Default for Dsp {
    fn default() -> Self {
        Self {
            low: [0.; 2],
            highlow: [0.; 2],
            env: 0.,
            gain: 0.,
            compressor: Default::default(),
        }
    }
}
fn db(x: f32) -> f32 {
    10f32.powf(x / 20.)
}
impl Dsp {
    fn configure(p: Params, rate: u32) -> Coeffs {
        let r = rate as f32;
        Coeffs {
            low: 1. - (-2. * std::f32::consts::PI * 200. / r).exp(),
            high: 1. - (-2. * std::f32::consts::PI * 4000. / r).exp(),
            attack: 1. - (-1. / (r * 0.005)).exp(),
            compressor: crate::compressor::CompressorCoeffs::new(rate),
            gate_release: 1. - (-1. / (r * 0.06)).exp(),
            gate_threshold: db(p.threshold),
            bass: db(p.bass),
            mid: db(p.mid),
            treble: db(p.treble),
            makeup: db(p.makeup),
            vol: p.volume / 100.,
        }
    }
    fn process(&mut self, mut x: [f32; 2], p: Params, c: &Coeffs) -> [f32; 2] {
        let level = x[0].abs().max(x[1].abs());
        if p.gate {
            let k = if level > self.env {
                c.attack
            } else {
                c.gate_release
            };
            self.env += k * (level - self.env);
            let target = if self.env >= c.gate_threshold { 1. } else { 0. };
            self.gain += (if target > self.gain {
                c.attack
            } else {
                c.gate_release
            }) * (target - self.gain);
            x[0] *= self.gain;
            x[1] *= self.gain;
        }
        if p.eq {
            for j in 0..2 {
                self.low[j] += c.low * (x[j] - self.low[j]);
                self.highlow[j] += c.high * (x[j] - self.highlow[j]);
                x[j] = self.low[j] * c.bass
                    + (self.highlow[j] - self.low[j]) * c.mid
                    + (x[j] - self.highlow[j]) * c.treble;
            }
        }
        x = self.compressor.process(
            x,
            p.comp,
            p.comp_threshold,
            p.ratio,
            c.makeup,
            &c.compressor,
        );
        [x[0] * c.vol, x[1] * c.vol]
    }
}
struct Coeffs {
    low: f32,
    high: f32,
    attack: f32,
    compressor: crate::compressor::CompressorCoeffs,
    gate_release: f32,
    gate_threshold: f32,
    bass: f32,
    mid: f32,
    treble: f32,
    makeup: f32,
    vol: f32,
}
fn pcm(x: f32) -> i16 {
    (x.clamp(-1., 1.) * 32767.) as i16
}
include!("engine_impl.rs");

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windows_audio_layout() {
        assert_eq!(std::mem::size_of::<Format>(), 18);
        assert_eq!(std::mem::size_of::<Header>(), 48);
        assert_eq!(std::mem::size_of::<InCaps>(), 80);
        assert_eq!(std::mem::size_of::<OutCaps>(), 84);
    }
    #[test]
    fn neutral_eq_preserves_signal() {
        let p = Params {
            eq: true,
            ..Params::default()
        };
        let c = Dsp::configure(p, 48000);
        let mut dsp = Dsp::default();
        for n in 0..10000 {
            let x = (n as f32 * 0.031).sin() * 0.7;
            let y = dsp.process([x, -x], p, &c);
            assert!((y[0] - x).abs() < 0.00001);
            assert!((y[1] + x).abs() < 0.00001);
        }
    }
    #[test]
    fn gate_closes_and_opens() {
        let p = Params {
            gate: true,
            threshold: -30.,
            ..Params::default()
        };
        let c = Dsp::configure(p, 48000);
        let mut dsp = Dsp::default();
        let mut y = [0.; 2];
        for _ in 0..48000 {
            y = dsp.process([0.001; 2], p, &c);
        }
        assert!(y[0].abs() < 0.00001);
        for _ in 0..4800 {
            y = dsp.process([0.5; 2], p, &c);
        }
        assert!(y[0] > 0.49);
    }
    #[test]
    fn compressor_reduces_loud_signal() {
        let p = Params {
            comp: true,
            comp_threshold: -24.,
            ratio: 4.,
            ..Params::default()
        };
        let c = Dsp::configure(p, 48000);
        let mut dsp = Dsp::default();
        let mut y = [0.; 2];
        for _ in 0..48000 {
            y = dsp.process([0.5; 2], p, &c);
        }
        assert!(y[0] > 0.05 && y[0] < 0.15);
    }
    #[test]
    #[ignore = "Requires a Windows playback device; sends silence only"]
    fn playback_smoke() {
        let shared = Arc::new(Shared::new());
        let engine = Engine::start(
            vec![],
            [-1, -2, -2, -2],
            Options {
                driver: 2,
                ..Options::default()
            },
            shared.clone(),
            false,
        );
        thread::sleep(Duration::from_millis(350));
        let status = shared.status.lock().unwrap().clone();
        engine.stop();
        assert_eq!(status, "active");
    }
    #[test]
    #[ignore = "Requires a Windows playback endpoint; sends silence only"]
    fn wasapi_shared_smoke() {
        let shared = Arc::new(Shared::new());
        let engine = Engine::start(
            vec![],
            [-1, -2, -2, -2],
            Options::default(),
            shared.clone(),
            false,
        );
        thread::sleep(Duration::from_millis(500));
        let status = shared.status.lock().unwrap().clone();
        engine.stop();
        assert_eq!(status, "active");
    }
}
