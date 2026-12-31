//! Rust VBN local audio transport. Peers announce their own service to the LAN.
use std::collections::{HashMap, VecDeque};
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    mpsc::{self, SyncSender},
    Arc, Mutex,
};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const GROUP: Ipv4Addr = Ipv4Addr::new(239, 255, 73, 42);
const DISCOVERY_PORT: u16 = 49831;
const MAX_FRAMES: usize = 240;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Settings {
    pub port: u16,
    pub incoming: [String; 4],
    pub targets: [String; 4],
    pub send: [bool; 4],
    pub send_source: [usize; 4],
    pub send_gain: [f32; 4],
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            port: 49832,
            incoming: Default::default(),
            targets: Default::default(),
            send: [false; 4],
            send_source: [0, 1, 2, 3],
            send_gain: [100.; 4],
        }
    }
}
pub fn address(s: &str) -> Option<SocketAddrV4> {
    s.trim()
        .parse::<SocketAddrV4>()
        .ok()
        .filter(|a| a.port() != 0 && !a.ip().is_unspecified())
}
pub fn incoming(s: &str) -> Option<(SocketAddrV4, usize)> {
    let (a, stream) = s.rsplit_once('#')?;
    let stream = stream.parse::<usize>().ok()?;
    (stream < 4).then_some((address(a)?, stream))
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Peer {
    pub name: String,
    pub addr: SocketAddrV4,
}
type Block = (usize, u32, Vec<[f32; 2]>);
type Inbox = (u32, VecDeque<[f32; 2]>);
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub incoming: [Option<u32>; 4],
    pub outgoing: [Option<u32>; 4],
}
pub struct Audio {
    settings: Mutex<Settings>,
    peers: Mutex<Vec<Peer>>,
    inbox: Mutex<[Inbox; 4]>,
    sender: Mutex<Option<SyncSender<Block>>>,
    activity: Mutex<[[Option<(u32, Instant)>; 4]; 2]>,
}
impl Audio {
    pub fn new() -> Self {
        Self {
            settings: Mutex::new(Settings::default()),
            peers: Mutex::new(Vec::new()),
            inbox: Mutex::new(std::array::from_fn(|_| (48000, VecDeque::new()))),
            sender: Mutex::new(None),
            activity: Mutex::new([[None; 4]; 2]),
        }
    }
    pub fn configure(&self, s: &Settings) {
        let mut old = self.settings.lock().unwrap();
        let mut inbox = self.inbox.lock().unwrap();
        let mut activity = self.activity.lock().unwrap();
        for i in 0..4 {
            if old.incoming[i] != s.incoming[i] {
                inbox[i].1.clear();
                activity[0][i] = None;
            }
            if old.targets[i] != s.targets[i] || old.send[i] != s.send[i] {
                activity[1][i] = None;
            }
        }
        *old = s.clone();
    }
    pub fn stats(&self) -> Stats {
        let a = self.activity.lock().unwrap();
        let recent = |entry: Option<(u32, Instant)>| {
            entry
                .filter(|(_, t)| t.elapsed() < Duration::from_millis(1500))
                .map(|(rate, _)| rate)
        };
        Stats {
            incoming: a[0].map(recent),
            outgoing: a[1].map(recent),
        }
    }
    pub fn peers(&self) -> Vec<Peer> {
        self.peers.lock().unwrap().clone()
    }
    pub fn send_routes(&self) -> [(bool, usize, f32); 4] {
        if self.sender.lock().unwrap().is_none() {
            return [(false, 0, 0.); 4];
        }
        let s = self.settings.lock().unwrap();
        std::array::from_fn(|i| {
            (
                s.send[i] && address(&s.targets[i]).is_some(),
                s.send_source[i].min(3),
                s.send_gain[i].clamp(0., 200.) / 100.,
            )
        })
    }
    pub fn send(&self, slot: usize, rate: u32, frames: Vec<[f32; 2]>) {
        if let Some(tx) = self.sender.lock().unwrap().as_ref() {
            let _ = tx.try_send((slot, rate, frames));
        }
    }
    pub fn take(&self, slot: usize) -> (u32, Vec<[f32; 2]>) {
        let mut inbox = self.inbox.lock().unwrap();
        let (rate, q) = &mut inbox[slot];
        (*rate, q.drain(..).collect())
    }
}
pub struct Service {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
    audio: Arc<Audio>,
    pub discovery_available: bool,
}
impl Service {
    pub fn start(audio: Arc<Audio>, port: u16) -> Result<Self, String> {
        let bind = |p| UdpSocket::bind((Ipv4Addr::UNSPECIFIED, p)).map_err(|e| e.to_string());
        let socket = bind(port)?;
        socket.set_nonblocking(true).map_err(|e| e.to_string())?;
        let discovery = bind(DISCOVERY_PORT).ok().and_then(|socket| {
            socket
                .join_multicast_v4(&GROUP, &Ipv4Addr::UNSPECIFIED)
                .ok()?;
            socket.set_multicast_ttl_v4(1).ok()?;
            socket.set_nonblocking(true).ok()?;
            Some(socket)
        });
        let discovery_available = discovery.is_some();
        let stop = Arc::new(AtomicBool::new(false));
        let flag = stop.clone();
        let (tx, rx) = mpsc::sync_channel::<Block>(64);
        *audio.sender.lock().unwrap() = Some(tx);
        let shared = audio.clone();
        let thread = std::thread::spawn(move || {
            let id = (SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos() as u64)
                ^ std::process::id() as u64;
            let name: String = std::env::var("COMPUTERNAME")
                .unwrap_or_else(|_| "RUST MIX".into())
                .chars()
                .take(48)
                .collect();
            let mut hello = b"RVBD".to_vec();
            hello.extend(id.to_le_bytes());
            hello.extend(port.to_le_bytes());
            hello.extend(name.as_bytes());
            let mut announced = Instant::now() - Duration::from_secs(2);
            let mut peers: HashMap<u64, (Peer, Instant)> = HashMap::new();
            let mut sequences = [0u32; 4];
            let mut last_received: [Option<(SocketAddrV4, u32, Instant)>; 4] = [None; 4];
            let mut buf = [0u8; 1600];
            while !flag.load(Ordering::Relaxed) {
                if announced.elapsed() >= Duration::from_secs(1) {
                    if let Some(discovery) = &discovery {
                        let _ = discovery.send_to(&hello, (GROUP, DISCOVERY_PORT));
                    }
                    announced = Instant::now();
                    peers.retain(|_, (_, t)| t.elapsed() < Duration::from_secs(4));
                    let mut list: Vec<_> = peers.values().map(|(p, _)| p.clone()).collect();
                    list.sort_by(|a, b| a.name.cmp(&b.name).then(a.addr.cmp(&b.addr)));
                    *shared.peers.lock().unwrap() = list;
                }
                for _ in 0..32 {
                    let Some(discovery) = &discovery else { break };
                    let Ok((n, from)) = discovery.recv_from(&mut buf) else {
                        break;
                    };
                    if n < 14 || &buf[..4] != b"RVBD" {
                        continue;
                    }
                    let other = u64::from_le_bytes(buf[4..12].try_into().unwrap());
                    let port = u16::from_le_bytes(buf[12..14].try_into().unwrap());
                    if other == id || port == 0 {
                        continue;
                    }
                    if let SocketAddr::V4(from) = from {
                        let name: String = String::from_utf8_lossy(&buf[14..n])
                            .chars()
                            .filter(|c| !c.is_control())
                            .take(48)
                            .collect();
                        peers.insert(
                            other,
                            (
                                Peer {
                                    name,
                                    addr: SocketAddrV4::new(*from.ip(), port),
                                },
                                Instant::now(),
                            ),
                        );
                    }
                }
                let settings = shared.settings.lock().unwrap().clone();
                for _ in 0..64 {
                    let Ok((n, from)) = socket.recv_from(&mut buf) else {
                        break;
                    };
                    if n < 13 || &buf[..4] != b"RVBA" || (n - 13) % 4 != 0 {
                        continue;
                    }
                    let stream = buf[4] as usize;
                    let rate = u32::from_le_bytes(buf[5..9].try_into().unwrap());
                    let seq = u32::from_le_bytes(buf[9..13].try_into().unwrap());
                    if stream >= 4 || !(8000..=192000).contains(&rate) {
                        continue;
                    }
                    let SocketAddr::V4(from) = from else { continue };
                    let mut inbox = shared.inbox.lock().unwrap();
                    for slot in 0..4 {
                        if incoming(&settings.incoming[slot]) != Some((from, stream)) {
                            continue;
                        }
                        if let Some((old_from, old_seq, when)) = last_received[slot] {
                            if old_from == from
                                && when.elapsed() < Duration::from_millis(500)
                                && seq.wrapping_sub(old_seq) as i32 <= 0
                            {
                                continue;
                            }
                        }
                        last_received[slot] = Some((from, seq, Instant::now()));
                        shared.activity.lock().unwrap()[0][slot] = Some((rate, Instant::now()));
                        let (old_rate, q) = &mut inbox[slot];
                        if *old_rate != rate {
                            q.clear();
                            *old_rate = rate;
                        }
                        for sample in buf[13..n].chunks_exact(4) {
                            let l = i16::from_le_bytes([sample[0], sample[1]]) as f32 / 32768.;
                            let r = i16::from_le_bytes([sample[2], sample[3]]) as f32 / 32768.;
                            if q.len() >= rate as usize / 12 {
                                q.pop_front();
                            }
                            q.push_back([l, r]);
                        }
                    }
                }
                for _ in 0..64 {
                    let Ok((slot, rate, frames)) = rx.try_recv() else {
                        break;
                    };
                    if slot >= 4 || !settings.send[slot] {
                        continue;
                    }
                    let Some(to) = address(&settings.targets[slot]) else {
                        continue;
                    };
                    for chunk in frames.chunks(MAX_FRAMES) {
                        let mut packet = Vec::with_capacity(13 + chunk.len() * 4);
                        packet.extend(b"RVBA");
                        packet.push(slot as u8);
                        packet.extend(rate.to_le_bytes());
                        packet.extend(sequences[slot].to_le_bytes());
                        sequences[slot] = sequences[slot].wrapping_add(1);
                        for f in chunk {
                            for &x in f {
                                packet.extend(((x.clamp(-1., 1.) * 32767.) as i16).to_le_bytes());
                            }
                        }
                        if socket.send_to(&packet, to).is_ok() {
                            shared.activity.lock().unwrap()[1][slot] = Some((rate, Instant::now()));
                        }
                    }
                }
                std::thread::sleep(Duration::from_millis(2));
            }
        });
        Ok(Self {
            stop,
            thread: Some(thread),
            audio,
            discovery_available,
        })
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        *self.audio.sender.lock().unwrap() = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
        self.audio.peers.lock().unwrap().clear();
        *self.audio.activity.lock().unwrap() = [[None; 4]; 2];
        for (_, q) in self.audio.inbox.lock().unwrap().iter_mut() {
            q.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn activity_expires_per_stream() {
        let audio = Audio::new();
        {
            let mut a = audio.activity.lock().unwrap();
            a[0][1] = Some((44100, Instant::now()));
            a[1][3] = Some((48000, Instant::now() - Duration::from_secs(3)));
        }
        let stats = audio.stats();
        assert_eq!(stats.incoming, [None, Some(44100), None, None]);
        assert_eq!(stats.outgoing, [None; 4]);
    }
    #[test]
    fn endpoints() {
        assert!(address("127.0.0.1:49832").is_some());
        assert!(address("127.0.0.1:0").is_none());
        assert!(incoming("192.168.1.4:49832#3").is_some());
        assert!(incoming("192.168.1.4:49832#4").is_none());
    }
    #[test]
    fn outgoing_routes_are_independent() {
        let audio = Audio::new();
        let mut settings: Settings = serde_json::from_str(r#"{"port":49832}"#).unwrap();
        assert_eq!(settings.send_source, [0, 1, 2, 3]);
        settings.targets[0] = "127.0.0.1:49832".into();
        settings.targets[2] = "127.0.0.1:49833".into();
        settings.send = [true, false, true, false];
        settings.send_source = [2, 1, 0, 3];
        settings.send_gain = [50., 100., 125., 100.];
        audio.configure(&settings);
        assert!(audio.send_routes().iter().all(|route| !route.0));
        let (tx, _rx) = mpsc::sync_channel(1);
        *audio.sender.lock().unwrap() = Some(tx);
        assert_eq!(
            audio.send_routes(),
            [
                (true, 2, 0.5),
                (false, 1, 1.),
                (true, 0, 1.25),
                (false, 3, 1.)
            ]
        );
        settings.send[0] = false;
        audio.configure(&settings);
        assert_eq!(audio.send_routes()[2], (true, 0, 1.25));
    }
}
