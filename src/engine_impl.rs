enum InputStream {
    Mm(Capture),
    Was(crate::wasapi::Capture),
    Network { slot: usize, rate: u32, queue: FrameQueue },
}
impl InputStream {
    fn open(route: &Route, opts: Options, index: usize, network_mixer: bool) -> Result<Self, String> {
        match route.source {
            SourceKind::Device if opts.driver == 2 => {
                Capture::open(route.device, opts).map(Self::Mm)
            }
            SourceKind::Device => crate::wasapi::Capture::open(route.device, opts).map(Self::Was),
            SourceKind::Loopback => {
                crate::wasapi::Capture::open_loopback(route.loopback, opts).map(Self::Was)
            }
            SourceKind::Application => {
                crate::wasapi::Capture::open_process(route.process_id, opts).map(Self::Was)
            }
            SourceKind::Network if network_mixer && index < 4 => Ok(Self::Network {
                slot: index, rate: 48000, queue: FrameQueue::new(48000),
            }),
            SourceKind::Network => Err("Network source requires RUSTVBN".into()),
        }
    }
    fn poll(&mut self) -> Result<(), String> {
        match self {
            Self::Mm(s) => s.poll(),
            Self::Was(s) => s.poll(),
            Self::Network { .. } => Ok(()),
        }
    }
    fn sample(&mut self, rate: u32) -> [f32; 2] {
        match self {
            Self::Mm(s) => s.sample(rate),
            Self::Was(s) => s.queue.sample(rate),
            Self::Network { queue, .. } => queue.sample(rate),
        }
    }
    fn receive(&mut self, net: &crate::net::Audio) {
        if let Self::Network { slot, rate, queue } = self {
            let (new_rate, frames) = net.take(*slot);
            if new_rate != *rate { *rate = new_rate; *queue = FrameQueue::new(new_rate); }
            for frame in frames { queue.push(frame); }
        }
    }
}
enum OutputStream {
    Mm(Playback),
    Was(crate::wasapi::Playback),
}
impl OutputStream {
    fn open(id: i32, opts: Options) -> Result<Self, String> {
        if opts.driver == 2 {
            Playback::open(id, opts).map(Self::Mm)
        } else {
            crate::wasapi::Playback::open(id, opts).map(Self::Was)
        }
    }
    fn available(&self, rate: u32) -> Result<usize, String> {
        match self {
            Self::Mm(s) => Ok(s
                .buffers
                .iter()
                .find(|b| Playback::ready(b))
                .map_or(0, |b| b.data.len() / 2)),
            Self::Was(s) => s.available().map(|n| n.min((rate / 100) as usize)),
        }
    }
    fn write(&mut self, frames: &[[f32; 2]]) -> Result<(), String> {
        match self {
            Self::Mm(s) => {
                let Some(b) = s.buffers.iter_mut().find(|b| Playback::ready(b)) else {
                    return Err("Нет свободного буфера".into());
                };
                if frames.len() != b.data.len() / 2 {
                    return Err("Неверный размер буфера".into());
                }
                for (dst, src) in b.data.chunks_exact_mut(2).zip(frames) {
                    dst[0] = pcm(src[0]);
                    dst[1] = pcm(src[1]);
                }
                if unsafe { waveOutWrite(s.h, &mut *b.hdr, HDR) } != 0 {
                    return Err("Ошибка записи выхода WinMM".into());
                }
                Ok(())
            }
            Self::Was(s) => s.write(frames),
        }
    }
}
// One stereo frame for each logical output. The two mixers use distinct
// routing rules and run in separate engines.
#[derive(Default)]
struct OutputFrame {
    buses: [[f32; 2]; 4],
}
impl OutputFrame {
    fn add(&mut self, network_mixer: bool, channel: usize, sample: [f32; 2]) {
        let destinations: &[usize] = if network_mixer {
            match channel { 0 => &[0], 1 => &[1], 2 => &[2], 3 => &[3], _ => &[] }
        } else {
            match channel { 0..=5 => &[0, 1], 6 => &[2], 7 => &[3], _ => &[] }
        };
        for &output in destinations {
            self.buses[output][0] += sample[0];
            self.buses[output][1] += sample[1];
        }
    }
    fn finish(mut self, master: f32) -> [[f32; 2]; 4] {
        for bus in &mut self.buses {
            for sample in bus { *sample = (*sample * master).clamp(-1., 1.); }
        }
        self.buses
    }
}
pub struct Engine {
    stop: Arc<AtomicBool>,
    thread: Option<thread::JoinHandle<()>>,
}
impl Engine {
    pub fn start(
        routes: Vec<Route>,
        outputs: [i32; 4],
        opts: Options,
        shared: Arc<Shared>,
        network_mixer: bool,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let thread = thread::spawn(move || {
            let _com = crate::wasapi::ComApartment::enter();
            let result = (|| -> Result<(), String> {
                let mut sinks = Vec::new();
                if opts.driver != 2 && routes.iter().any(|r| {
                    r.params.enabled
                        && r.source == SourceKind::Loopback
                        && outputs.contains(&r.loopback)
                }) {
                    return Err("Loopback input cannot use the same device as an output".into());
                }
                let output_opts = if opts.driver == 1
                    && routes.iter().any(|r| {
                        r.params.enabled
                            && matches!(r.source, SourceKind::Loopback | SourceKind::Application)
                    })
                {
                    Options { driver: 0, ..opts }
                } else {
                    opts
                };
                let mut used = Vec::new();
                for (i, id) in outputs.iter().copied().enumerate() {
                    if id == -2 {
                        continue;
                    }
                    if used.contains(&id) {
                        return Err("Выходы должны использовать разные устройства".into());
                    }
                    used.push(id);
                    sinks.push((
                        i,
                        OutputStream::open(id, output_opts)
                            .map_err(|e| format!("Выход {}: {e}", i + 1))?,
                        FrameQueue::new(opts.rate),
                    ));
                }
                let mut inputs = Vec::new();
                for (i, r) in routes.iter().enumerate() {
                    inputs.push(if r.params.enabled
                        && match r.source {
                            SourceKind::Device => r.device != -2,
                            SourceKind::Loopback => r.loopback != -2,
                            SourceKind::Application => r.process_id != 0,
                            SourceKind::Network => true,
                        }
                    {
                        Some(
                            InputStream::open(r, opts, i, network_mixer)
                                .map_err(|e| format!("Вход {}: {e}", i + 1))?,
                        )
                    } else {
                        None
                    });
                }
                let mut dsp: Vec<Dsp> = (0..routes.len()).map(|_| Dsp::default()).collect();
                let mut last = [Params::default(); 8];
                let mut coeff: Vec<_> = last[..routes.len()]
                    .iter()
                    .map(|&p| Dsp::configure(p, opts.rate))
                    .collect();
                let max_frames = (opts.rate as usize * opts.buffer_ms.max(4) as usize / 4000)
                    .max((opts.rate / 100) as usize)
                    + 2;
                let mut extra = vec![[0.; 2]; max_frames];
                let mut channels: [Vec<[f32;2]>;4] = std::array::from_fn(|_| vec![[0.;2]; max_frames]);
                let mut virtual_tick = std::time::Instant::now();
                *shared.status.lock().unwrap() = "active".into();
                while !flag.load(Ordering::Relaxed) {
                    for cap in inputs.iter_mut().flatten() {
                        cap.poll()?;
                        cap.receive(&shared.net);
                    }
                    let params = *shared.params.lock().unwrap();
                    let master = *shared.master.lock().unwrap() / 100.;
                    if params != last {
                        for i in 0..routes.len() {
                            coeff[i] = Dsp::configure(params[i], opts.rate);
                        }
                        last = params;
                    }
                    let n = if let Some((_, out, _)) = sinks.first() {
                        out.available(opts.rate)?.min(max_frames)
                    } else if virtual_tick.elapsed() >= Duration::from_millis(10) {
                        virtual_tick = std::time::Instant::now();
                        (opts.rate / 100) as usize
                    } else {
                        0
                    };
                    if n > 0 {
                        let send = if network_mixer { shared.net.send_routes() } else { [(false,0,0.);4] };
                        let mut network_blocks: [Vec<[f32;2]>;4] = std::array::from_fn(|i|
                            if send[i].0 { Vec::with_capacity(n) } else { Vec::new() });
                        let mut peaks = [0f32; 8];
                        let mut peak = 0f32;
                        for frame_index in 0..n {
                            let mut routed=OutputFrame::default();
                            for i in 0..inputs.len() {
                                if let Some(cap) = &mut inputs[i] {
                                    let x = cap.sample(opts.rate);
                                    if !params[i].enabled || params[i].mute { continue; }
                                    let y = dsp[i].process(x, params[i], &coeff[i]);
                                    routed.add(network_mixer, i, y);
                                    peaks[i] = peaks[i].max(y[0].abs().max(y[1].abs()));
                                }
                            }
                            let outputs=routed.finish(master);
                            for slot in 0..4 {
                                channels[slot][frame_index]=outputs[slot];
                                peak=peak.max(outputs[slot][0].abs().max(outputs[slot][1].abs()));
                                if send[slot].0 {
                                    let (_, source, gain) = send[slot];
                                    network_blocks[slot].push(outputs[source].map(|x| (x * gain).clamp(-1.,1.)));
                                }
                            }
                        }
                        for (slot, frames) in network_blocks.into_iter().enumerate() {
                            if !frames.is_empty() { shared.net.send(slot, opts.rate, frames); }
                        }
                        for (i, p) in peaks.iter().enumerate() {
                            shared.peaks[i].store(p.to_bits(), Ordering::Relaxed);
                        }
                        shared.peak.store(peak.to_bits(), Ordering::Relaxed);
                        if let Some((slot, primary, _)) = sinks.first_mut() {
                            primary.write(&channels[*slot][..n])?;
                        }
                        for (slot, _, queue) in sinks.iter_mut().skip(1) {
                            for &x in &channels[*slot][..n] { queue.push(x); }
                        }
                    }
                    for (_, out, queue) in sinks.iter_mut().skip(1) {
                        let n = out.available(opts.rate)?.min(extra.len());
                        if n > 0 {
                            for x in &mut extra[..n] {
                                *x = queue.sample(opts.rate);
                            }
                            out.write(&extra[..n])?;
                        }
                    }
                    thread::sleep(Duration::from_millis(1));
                }
                Ok(())
            })();
            *shared.status.lock().unwrap() = match result {
                Ok(()) => "stopped".into(),
                Err(e) => e,
            };
            for p in &shared.peaks {
                p.store(0, Ordering::Relaxed);
            }
            shared.peak.store(0, Ordering::Relaxed);
        });
        Self {
            stop,
            thread: Some(thread),
        }
    }
    pub fn finished(&self) -> bool {
        self.thread.as_ref().map_or(true, |t| t.is_finished())
    }
    pub fn stop(mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

#[cfg(test)]
mod routing_tests {
    use super::*;
    #[test]
    fn rustmix_shared_and_dedicated_outputs() {
        let mut frame=OutputFrame::default();
        for channel in 0..6 { frame.add(false,channel,[0.05,0.02]); }
        frame.add(false,6,[0.4,-0.2]);
        frame.add(false,7,[-0.3,0.1]);
        let out=frame.finish(0.5);
        assert_eq!(out[0],out[1]);
        assert!((out[0][0]-0.15).abs()<0.00001);
        assert_eq!(out[2],[0.2,-0.1]);
        assert_eq!(out[3],[-0.15,0.05]);
    }
    #[test]
    fn vbn_channels_have_independent_outputs() {
        let mut frame=OutputFrame::default();
        for channel in 0..4 { frame.add(true,channel,[(channel+1) as f32 * 0.1,0.]); }
        let out=frame.finish(0.5);
        for channel in 0..4 {
            assert!((out[channel][0] - (channel+1) as f32 * 0.05).abs()<0.00001);
            assert_eq!(out[channel][1],0.);
        }
    }
    #[test]
    fn dedicated_channels_do_not_enter_shared_outputs() {
        let mut frame=OutputFrame::default();
        frame.add(false,6,[1.,0.]); frame.add(false,7,[0.,1.]);
        assert_eq!(frame.finish(1.),[[0.,0.],[0.,0.],[1.,0.],[0.,1.]]);
    }
}
