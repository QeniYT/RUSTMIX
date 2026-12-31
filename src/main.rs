#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod audio;
mod btr;
mod compressor;
mod config;
mod dial;
mod game;
mod i18n;
mod keys;
mod motion;
mod native;
mod net;
mod sound;
mod tray_popup;
mod ui;
mod updater;
mod wasapi;

use audio::{Engine, Params, Route, Shared, SourceKind};
use config::{Binding, Config};
use i18n::T;
use native::*;
use std::ptr::{null, null_mut};
use std::sync::{atomic::Ordering, Arc};
use std::time::Instant;
use ui::{Action, Hit, Meter, Page, Param, Pop, View};

fn lcd_step(mode: u8, backward: bool) -> u8 {
    (mode % 6 + if backward { 5 } else { 1 }) % 6
}

#[cfg(test)]
mod lcd_navigation_tests {
    use super::lcd_step;
    #[test]
    fn cycles_in_both_directions() {
        assert_eq!(lcd_step(5, false), 0);
        assert_eq!(lcd_step(0, true), 5);
        for mode in 0..6 {
            assert_eq!(lcd_step(lcd_step(mode, false), true), mode);
        }
    }
}

#[link(name = "user32")]
extern "system" {
    fn FindWindowW(cls: *const u16, title: *const u16) -> H;
    fn PostMessageW(h: H, m: u32, w: usize, l: isize) -> i32;
    fn RegisterWindowMessageW(s: *const u16) -> u32;
    fn OpenClipboard(h: H) -> i32;
    fn CloseClipboard() -> i32;
    fn EmptyClipboard() -> i32;
    fn SetClipboardData(format: u32, data: H) -> H;
    fn GetClipboardData(format: u32) -> H;
}
#[link(name = "kernel32")]
extern "system" {
    fn GlobalAlloc(flags: u32, bytes: usize) -> H;
    fn GlobalLock(mem: H) -> *mut u8;
    fn GlobalUnlock(mem: H) -> i32;
    fn GetLocalTime(time: *mut LocalSystemTime);
}
#[repr(C)]
#[derive(Default)]
struct LocalSystemTime {
    year: u16,
    month: u16,
    weekday: u16,
    day: u16,
    hour: u16,
    minute: u16,
    second: u16,
    milliseconds: u16,
}
fn local_timestamp() -> String {
    let mut time = LocalSystemTime::default();
    unsafe { GetLocalTime(&mut time) };
    format!("{:02}:{:02}:{:02}", time.hour, time.minute, time.second)
}
#[repr(C)]
struct ChooseColorW {
    size: u32,
    owner: H,
    instance: H,
    color: u32,
    custom: *mut u32,
    flags: u32,
    data: isize,
    hook: usize,
    template: *const u16,
}
#[repr(C)]
struct OpenFileNameW {
    size: u32,
    owner: H,
    instance: H,
    filter: *const u16,
    custom_filter: *mut u16,
    max_custom_filter: u32,
    filter_index: u32,
    file: *mut u16,
    max_file: u32,
    file_title: *mut u16,
    max_file_title: u32,
    initial_dir: *const u16,
    title: *const u16,
    flags: u32,
    file_offset: u16,
    file_extension: u16,
    default_extension: *const u16,
    data: isize,
    hook: usize,
    template: *const u16,
    reserved: *mut std::ffi::c_void,
    reserved2: u32,
    flags_ex: u32,
}
#[link(name = "comdlg32")]
extern "system" {
    fn ChooseColorW(dialog: *mut ChooseColorW) -> i32;
    fn GetOpenFileNameW(dialog: *mut OpenFileNameW) -> i32;
    fn GetSaveFileNameW(dialog: *mut OpenFileNameW) -> i32;
}
fn choose_color(hwnd: H, initial: u32) -> Option<u32> {
    let mut custom = [0u32; 16];
    let mut dialog = ChooseColorW {
        size: std::mem::size_of::<ChooseColorW>() as u32,
        owner: hwnd,
        instance: 0,
        color: initial,
        custom: custom.as_mut_ptr(),
        flags: 0x0000_0001 | 0x0000_0002,
        data: 0,
        hook: 0,
        template: null(),
    };
    unsafe { (ChooseColorW(&mut dialog) != 0).then_some(dialog.color) }
}
fn pick_theme_file(hwnd: H, save: bool) -> Option<std::path::PathBuf> {
    let filter: Vec<u16> = "RUST MIX theme (*.rmtheme)\0*.rmtheme\0All files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title: Vec<u16> = if save {
        "Export RUST MIX theme"
    } else {
        "Import RUST MIX theme"
    }
    .encode_utf16()
    .chain(Some(0))
    .collect();
    let default_ext: Vec<u16> = "rmtheme\0".encode_utf16().collect();
    let mut file = [0u16; 32768];
    let mut dialog = OpenFileNameW {
        size: std::mem::size_of::<OpenFileNameW>() as u32,
        owner: hwnd,
        instance: 0,
        filter: filter.as_ptr(),
        custom_filter: null_mut(),
        max_custom_filter: 0,
        filter_index: 1,
        file: file.as_mut_ptr(),
        max_file: file.len() as u32,
        file_title: null_mut(),
        max_file_title: 0,
        initial_dir: null(),
        title: title.as_ptr(),
        flags: 0x0000_0008
            | 0x0000_0800
            | 0x0008_0000
            | if save { 0x0000_0002 } else { 0x0000_1000 },
        file_offset: 0,
        file_extension: 0,
        default_extension: default_ext.as_ptr(),
        data: 0,
        hook: 0,
        template: null(),
        reserved: null_mut(),
        reserved2: 0,
        flags_ex: 0,
    };
    let ok = unsafe {
        if save {
            GetSaveFileNameW(&mut dialog)
        } else {
            GetOpenFileNameW(&mut dialog)
        }
    };
    if ok == 0 {
        return None;
    }
    let end = file.iter().position(|&x| x == 0).unwrap_or(file.len());
    Some(std::path::PathBuf::from(String::from_utf16_lossy(
        &file[..end],
    )))
}
fn clipboard_set(text: &str) -> bool {
    let mut wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    unsafe {
        if OpenClipboard(0) == 0 {
            return false;
        }
        let _ = EmptyClipboard();
        let mem = GlobalAlloc(0x0002, wide.len() * 2);
        if mem == 0 {
            CloseClipboard();
            return false;
        }
        let ptr = GlobalLock(mem);
        if ptr.is_null() {
            CloseClipboard();
            return false;
        }
        std::ptr::copy_nonoverlapping(wide.as_mut_ptr().cast::<u8>(), ptr, wide.len() * 2);
        let _ = GlobalUnlock(mem);
        let ok = SetClipboardData(13, mem) != 0;
        let _ = CloseClipboard();
        ok
    }
}
fn clipboard_get() -> Option<String> {
    unsafe {
        if OpenClipboard(0) == 0 {
            return None;
        }
        let mem = GetClipboardData(13);
        if mem == 0 {
            CloseClipboard();
            return None;
        }
        let ptr = GlobalLock(mem);
        if ptr.is_null() {
            CloseClipboard();
            return None;
        }
        let mut len = 0usize;
        while len < 4096 && *(ptr.add(len * 2) as *const u16) != 0 {
            len += 1;
        }
        let out = String::from_utf16_lossy(std::slice::from_raw_parts(ptr.cast::<u16>(), len));
        let _ = GlobalUnlock(mem);
        let _ = CloseClipboard();
        Some(out)
    }
}
#[derive(Clone, Copy)]
enum Status {
    Ready,
    Running,
    Stopped,
    AudioError,
    ConfigError,
    Conflict,
}
#[derive(Clone, Copy)]
struct Drag {
    param: Param,
    x: i32,
    y: i32,
    value: f32,
}
#[derive(Clone, Copy)]
struct WindowResize {
    edges: u8,
    cursor: Point,
    rect: R,
}
#[derive(Clone, Copy)]
struct LayoutAnimation {
    resized: bool,
    start: Instant,
    from: R,
    to: R,
}
struct App {
    sounds: sound::Player,
    sound_drag: bool,
    hwnd: H,
    icon: H,
    icons: [H; config::ICON_COUNT],
    taskbar: u32,
    tray_ok: bool,
    tray_popup: H,
    tray_scale: f32,
    tray_vbn: bool,
    tray_hover: Option<usize>,
    tray_pressed: Option<usize>,
    tray_wheel: i32,
    closing: bool,
    visible: bool,
    cfg: Config,
    draft: Option<Config>,
    ins: Vec<(i32, String)>,
    outs: Vec<(i32, String)>,
    loopbacks: Vec<(i32, String)>,
    apps: Vec<AppProcess>,
    audio_seen: std::collections::HashMap<u32, Instant>,
    audio_scan_at: Instant,
    audio_samples: std::sync::mpsc::Receiver<(Instant, Vec<(u32, f32)>)>,
    selected: usize,
    net_out_selected: usize,
    net_focus_out: bool,
    page: Page,
    popup: Option<Pop>,
    scroll: usize,
    capture: Option<usize>,
    pressed: Option<Action>,
    hover: Option<Action>,
    tracking_mouse: bool,
    drag: Option<Drag>,
    window_resize: Option<WindowResize>,
    remembered: [i32; 4],
    graphics: Graphics,
    hits: Vec<Hit>,
    base_hits: Vec<Hit>,
    meters: Vec<Meter>,
    dirty: bool,
    shared: Arc<Shared>,
    engine: Option<Engine>,
    other_engine: Option<Engine>,
    other_shared: Arc<Shared>,
    other_selected: usize,
    other_remembered: [i32; 4],
    status: Status,
    detail: String,
    save_at: Option<Instant>,
    peaks: [f32; 8],
    master_peak: f32,
    registered: bool,
    wheel: i32,
    color_edit: Option<(usize, String)>,
    vbn: bool,
    btr: bool,
    btr_receiver: btr::Receiver,
    btr_scroll: usize,
    narrow_rect: Option<R>,
    layout_anim: Option<LayoutAnimation>,
    fader_anim: Option<(Instant, f32, f32)>,
    dial_drag: Option<dial::Drag>,
    dial_target_out: bool,
    dial_anim: Option<(Instant, f32, f32)>,
    volume_frame: bool,
    mixer_anim: Option<(Instant, motion::Visual, motion::Visual)>,
    mixer_frame: bool,
    last_tick: Instant,
    last_lcd_frame: u64,
    lcd_mode: u8,
    game: game::Game,
    lcd_lines: Vec<String>,
    started_at: Instant,
    net_service: Option<net::Service>,
    peers: Vec<net::Peer>,
    net_edit: Option<(usize, String)>,
    peer_poll: Instant,
    last_net_stats: net::Stats,
    update_indicator: bool,
}
static mut APP: *mut App = null_mut();
fn smoother(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * t * (t * (t * 6. - 15.) + 10.)
}
#[cfg(test)]
mod animation_tests {
    use super::smoother;
    #[test]
    fn easing_has_still_endpoints_and_is_monotonic() {
        assert_eq!(smoother(0.), 0.);
        assert_eq!(smoother(1.), 1.);
        assert!((smoother(0.5) - 0.5).abs() < 0.0001);
        let mut previous = 0.;
        for n in 1..=100 {
            let current = smoother(n as f32 / 100.);
            assert!(current + 0.00001 >= previous && current <= 1.00001);
            previous = current;
        }
    }
}
impl App {
    fn sound_blocked(&self) -> bool {
        let captured = |routes: &[Route]| {
            routes.iter().any(|r| {
                r.params.enabled
                    && match r.source {
                        SourceKind::Loopback => crate::wasapi::same_render_endpoint(-1, r.loopback),
                        SourceKind::Application => r.process_id == std::process::id(),
                        _ => false,
                    }
            })
        };
        (self.engine.is_some() && captured(&self.cfg.routes))
            || (self.other_engine.is_some() && captured(&self.cfg.vbn_mixer.routes))
    }
    fn cue(&mut self, cue: sound::Cue) {
        let settings = self.draft.as_ref().unwrap_or(&self.cfg).ui_sound;
        if settings.enabled && settings.volume > 0 && !self.sound_blocked() {
            self.sounds.play(cue, settings);
        }
    }
    fn set_sound_at(&mut self, x: i32) {
        let (lx, _) = self.graphics.coords(x, 0);
        let r = ui::sound_track(self.wide());
        let volume = (((lx - r.x - 5) as f32 / (r.w - 10) as f32) * 100.)
            .round()
            .clamp(0., 100.) as u8;
        self.set_sound_volume(volume);
    }
    fn set_sound_volume(&mut self, volume: u8) {
        let mut changed = false;
        if let Some(c) = &mut self.draft {
            changed = c.ui_sound.volume != volume;
            c.ui_sound.volume = volume.min(100);
        }
        if changed {
            self.cue(sound::Cue::Slider(volume));
            self.invalidate(true);
        }
    }
    fn wide(&self) -> bool {
        self.vbn
    }
    fn switch_mixer(&mut self, network: bool) {
        if self.vbn == network {
            return;
        }
        self.cfg.swap_mixer();
        std::mem::swap(&mut self.engine, &mut self.other_engine);
        std::mem::swap(&mut self.shared, &mut self.other_shared);
        std::mem::swap(&mut self.selected, &mut self.other_selected);
        std::mem::swap(&mut self.remembered, &mut self.other_remembered);
        self.vbn = network;
        self.tray_vbn = network;
        self.selected = self.selected.min(self.cfg.routes.len().saturating_sub(1));
        self.peaks = [0.; 8];
        self.master_peak = 0.;
        self.status = if self.engine.is_some() {
            Status::Running
        } else {
            Status::Ready
        };
        self.register();
        self.sync();
    }
    fn displayed_volume_for(&self, output: bool) -> f32 {
        if self.net_focus_out == output {
            if let Some((start, from, to)) = self.fader_anim {
                let t = (start.elapsed().as_secs_f32() / 0.42).clamp(0., 1.);
                from + (to - from) * smoother(t)
            } else if self.vbn && output {
                self.cfg.net.send_gain[self.net_out_selected]
            } else {
                self.cfg.routes[self.selected].params.volume
            }
        } else if self.vbn && output {
            self.cfg.net.send_gain[self.net_out_selected]
        } else {
            self.cfg.routes[self.selected].params.volume
        }
    }
    fn displayed_dial(&self, output: bool) -> f32 {
        if self.dial_target_out == output {
            if let Some(drag) = self.dial_drag.filter(|d| d.moved) {
                return dial::magnetic(drag.raw);
            }
        }
        if self.net_focus_out == output {
            if let Some((start, from, to)) = self.dial_anim {
                let t = (start.elapsed().as_secs_f32() / 0.42).clamp(0., 1.);
                from + (to - from) * smoother(t)
            } else if output {
                self.net_out_selected as f32
            } else {
                self.selected as f32
            }
        } else if output {
            self.net_out_selected as f32
        } else {
            self.selected as f32
        }
    }
    fn displayed_mixer(&self) -> motion::Visual {
        if let Some((start, from, to)) = self.mixer_anim {
            from.mix(to, smoother(start.elapsed().as_secs_f32() / 0.32))
        } else {
            motion::Visual::from_params(self.cfg.routes[self.selected].params)
        }
    }
    fn animate_mixer_from(&mut self, from: motion::Visual) {
        if !self.vbn && self.page == Page::Main {
            self.mixer_anim = Some((
                Instant::now(),
                from,
                motion::Visual::from_params(self.cfg.routes[self.selected].params),
            ));
        }
    }
    fn toggle_channel(&mut self, i: usize) {
        if self.page != Page::Main
            || self.layout_anim.is_some()
            || self.popup.is_some()
            || i >= self.cfg.routes.len()
        {
            return;
        }
        self.cfg.routes[i].params.enabled = !self.cfg.routes[i].params.enabled;
        self.cue(sound::Cue::Switch);
        self.changed();
        self.restart();
    }
    fn event(&mut self, message: &str) {
        let message = if self.cfg.language == 0 {
            match message {
                "Audio started" => "Аудио запущено",
                "Audio stopped" => "Аудио остановлено",
                "RUSTVBN service started" => "Служба RUSTVBN запущена",
                "RUSTVBN service stopped" => "Служба RUSTVBN остановлена",
                "RUSTVBN: discovery unavailable; use IP and port" => {
                    "Поиск недоступен: введите IP и порт"
                }
                other => other,
            }
        } else if self.cfg.language == 30 {
            match message {
                "Audio started" => "Аўдыё запушчана",
                "Audio stopped" => "Аўдыё спынена",
                "RUSTVBN service started" => "Служба RUSTVBN запушчана",
                "RUSTVBN service stopped" => "Служба RUSTVBN спынена",
                "RUSTVBN: discovery unavailable; use IP and port" => {
                    "Пошук недаступны: увядзіце IP і порт"
                }
                other => other,
            }
        } else {
            message
        };
        self.lcd_lines
            .push(format!("{} {message}", local_timestamp()));
        if self.lcd_lines.len() > 40 {
            self.lcd_lines.remove(0);
        }
    }
    fn clear_selected_network_input(&mut self) {
        if self.vbn
            && self.selected < 4
            && self.cfg.routes[self.selected].source == SourceKind::Network
        {
            self.cfg.net.incoming[self.selected].clear();
        }
    }
    fn animate_layout(&mut self, opening: bool) {
        unsafe {
            let mut from = R::default();
            if GetWindowRect(self.hwnd, &mut from) == 0 {
                return;
            }
            let mut work = R {
                l: 0,
                t: 0,
                r: 1280,
                b: 900,
            };
            SystemParametersInfoW(0x30, 0, (&mut work as *mut R).cast(), 0);
            let width = from.r - from.l;
            let height = from.b - from.t;
            let target_width = if opening {
                self.narrow_rect = Some(from);
                ((width as f32 * 1.5).round() as i32)
                    .min(work.r - work.l - 16)
                    .max(width)
            } else {
                self.narrow_rect
                    .take()
                    .map(|r| r.r - r.l)
                    .unwrap_or(width)
                    .min(work.r - work.l - 16)
            };
            let center = (from.l + from.r) / 2;
            let left =
                (center - target_width / 2).clamp(work.l, (work.r - target_width).max(work.l));
            let top = from.t.clamp(work.t, (work.b - height).max(work.t));
            self.layout_anim = Some(LayoutAnimation {
                start: Instant::now(),
                from,
                resized: false,
                to: R {
                    l: left,
                    t: top,
                    r: left + target_width,
                    b: top + height,
                },
            });
        }
    }
    fn poll_audio_activity(&mut self) {
        use std::time::Duration;
        let now = Instant::now();
        for (sampled_at, sessions) in self.audio_samples.try_iter() {
            for (pid, peak) in sessions {
                if peak > 0.0001 {
                    self.audio_seen.insert(pid, sampled_at);
                }
            }
        }
        self.audio_seen
            .retain(|_, time| now.duration_since(*time) < Duration::from_secs(30));
    }
    fn refresh_audio_apps(&mut self) {
        self.poll_audio_activity();
        let now = Instant::now();
        let processes = running_apps();
        let mut apps: Vec<_> = processes
            .iter()
            .filter(|a| self.audio_seen.contains_key(&a.pid))
            .map(|a| {
                // Process loopback includes descendants of the selected process.
                let mut root = a;
                for _ in 0..32 {
                    let Some(parent) = processes.iter().find(|p| {
                        p.pid == root.parent
                            && p.pid != root.pid
                            && p.name.eq_ignore_ascii_case(&root.name)
                    }) else {
                        break;
                    };
                    root = parent;
                }
                root.clone()
            })
            .collect();
        // Keep the existing representative when several processes share an executable.
        apps.sort_by_key(|a| {
            (
                a.name.to_lowercase(),
                !self.apps.iter().any(|old| old.pid == a.pid),
                a.pid,
            )
        });
        apps.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name));
        self.audio_scan_at = now;
        if apps != self.apps {
            self.apps = apps;
            self.scroll = self.scroll.min(
                self.apps
                    .len()
                    .saturating_sub(ui::popup_capacity(Pop::Applications)),
            );
            self.invalidate(true);
        }
    }
    fn view<'a>(&'a self, status: &'a str) -> View<'a> {
        View {
            cfg: &self.cfg,
            settings: self.draft.as_ref(),
            ins: &self.ins,
            outs: &self.outs,
            loopbacks: &self.loopbacks,
            apps: &self.apps,
            selected: self.selected,
            net_out_selected: self.net_out_selected,
            net_focus_out: self.net_focus_out,
            game: self.game.snapshot(),
            page: self.page,
            vbn: self.vbn,
            btr: self.btr,
            btr_devices: self.btr_receiver.devices(),
            btr_message: self.btr_receiver.message(),
            btr_scroll: self.btr_scroll,
            fader_volume: self.displayed_volume_for(false),
            send_volume: self.displayed_volume_for(true),
            dial_position: self.displayed_dial(false),
            net_dial_position: self.displayed_dial(true),
            mixer_visual: Some(self.displayed_mixer()),
            lcd_mode: self.lcd_mode,
            lcd_lines: &self.lcd_lines,
            peers: &self.peers,
            net_running: self.net_service.is_some(),
            net_stats: self.shared.net.stats(),
            net_edit: self.net_edit.as_ref().map(|(i, s)| (*i, s.as_str())),
            popup: self.popup,
            popup_scroll: self.scroll,
            capture: self.capture,
            color_edit: self.color_edit.as_ref().map(|(i, s)| (*i, s.as_str())),
            pressed: self.pressed,
            hover: self.hover,
            running: self.engine.is_some(),
            status,
            icons: self.icons,
        }
    }
    fn text(&self, k: T) -> &'static str {
        i18n::text(self.cfg.language, k)
    }
    fn invalidate(&mut self, scene: bool) {
        self.dirty |= scene;
        if self.visible {
            unsafe {
                InvalidateRect(self.hwnd, null(), 0);
            }
        }
    }
    fn status_text(&self) -> String {
        let k = match self.status {
            Status::Ready => T::Ready,
            Status::Running => T::Running,
            Status::Stopped => T::Stopped,
            Status::AudioError => T::AudioError,
            Status::ConfigError => T::ConfigError,
            Status::Conflict => T::Conflict,
        };
        self.text(k).into()
    }
    fn sync(&self) {
        self.shared.net.configure(&self.cfg.net);
        let mut a = [Params::default(); 8];
        for (i, r) in self.cfg.routes.iter().enumerate() {
            a[i] = r.params;
        }
        *self.shared.params.lock().unwrap() = a;
        *self.shared.master.lock().unwrap() = if self.cfg.master_mute {
            0.
        } else {
            self.cfg.master
        };
    }
    fn changed(&mut self) {
        self.sync();
        self.save_at = Some(Instant::now());
        self.invalidate(true);
        if self.tray_popup != 0 {
            unsafe { InvalidateRect(self.tray_popup, null(), 0) };
        }
    }
    fn save(&mut self) {
        self.save_at = None;
        let mut canonical = self.cfg.clone();
        if self.vbn {
            canonical.swap_mixer();
        }
        if let Err(e) = config::save(&canonical, &self.ins, &self.outs, &self.loopbacks) {
            self.status = Status::ConfigError;
            self.detail = e;
            self.log();
        }
    }
    fn log(&self) {
        if let Some(dir) = config::path().parent() {
            let _ = std::fs::write(dir.join("rustmix.log"), &self.detail);
        }
    }
    fn start(&mut self) {
        if self.engine.is_some() {
            return;
        }
        self.sync();
        self.sounds.cancel();
        self.engine = Some(Engine::start(
            self.cfg.routes.clone(),
            self.cfg.outputs,
            self.cfg.audio,
            self.shared.clone(),
            self.vbn,
        ));
        self.status = Status::Running;
        self.event("Audio started");
        self.invalidate(true);
    }
    fn stop(&mut self) {
        if let Some(e) = self.engine.take() {
            e.stop();
        }
        self.status = Status::Stopped;
        self.event("Audio stopped");
        self.peaks = [0.; 8];
        self.master_peak = 0.;
        self.invalidate(true);
    }
    fn restart(&mut self) {
        if self.engine.is_some() {
            self.stop();
            self.start();
        }
    }
    fn restart_other(&mut self) {
        let Some(engine) = self.other_engine.take() else {
            return;
        };
        engine.stop();
        self.sounds.cancel();
        let m = &self.cfg.vbn_mixer;
        let mut params = [Params::default(); 8];
        for (i, r) in m.routes.iter().enumerate() {
            params[i] = r.params;
        }
        *self.other_shared.params.lock().unwrap() = params;
        *self.other_shared.master.lock().unwrap() = if m.master_mute { 0. } else { m.master };
        self.other_engine = Some(Engine::start(
            m.routes.clone(),
            m.outputs,
            self.cfg.audio,
            self.other_shared.clone(),
            !self.vbn,
        ));
    }
    fn register(&mut self) {
        self.registered = keys::register(
            self.hwnd,
            &self.cfg.active_bindings(),
            self.cfg.routes.len(),
        );
        if !self.registered {
            self.status = Status::Conflict;
        }
    }
    fn toggle_master(&mut self) {
        self.cfg.master_mute = !self.cfg.master_mute;
        self.cue(sound::Cue::Switch);
        self.changed();
    }
    fn hotkey(&mut self, id: usize) {
        if self.capture.is_some() {
            return;
        }
        if id == 9 {
            self.toggle_master();
        } else if id > 0 && id <= self.cfg.routes.len() {
            let p = &mut self.cfg.routes[id - 1].params;
            p.mute = !p.mute;
            self.cue(sound::Cue::Switch);
            self.changed();
        }
    }
    fn commit_color_edit(&mut self) -> bool {
        let Some((index, value)) = self.color_edit.take() else {
            return true;
        };
        let hex = value.trim().strip_prefix('#').unwrap_or(value.trim());
        if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            native::message(self.hwnd, self.text(T::CodeInvalid), self.text(T::Theme));
            self.color_edit = Some((index, value));
            return false;
        }
        let Ok(red) = u8::from_str_radix(&hex[0..2], 16) else {
            return false;
        };
        let Ok(green) = u8::from_str_radix(&hex[2..4], 16) else {
            return false;
        };
        let Ok(blue) = u8::from_str_radix(&hex[4..6], 16) else {
            return false;
        };
        if let Some(c) = &mut self.draft {
            let mut colors = c
                .custom_palette
                .unwrap_or_else(|| palette(c.theme).colors());
            colors[index] = rgb(red, green, blue);
            c.custom_palette = Some(colors);
        }
        self.invalidate(true);
        true
    }
    fn character(&mut self, character: u32) {
        if self.net_edit.is_some() {
            match character {
                13 => {
                    self.commit_net_edit();
                }
                27 => {
                    self.net_edit = None;
                }
                8 => {
                    if let Some((_, s)) = &mut self.net_edit {
                        s.pop();
                    }
                }
                c if c <= 127 => {
                    if let Some((_, s)) = &mut self.net_edit {
                        let c = char::from_u32(c).unwrap_or_default();
                        if (c.is_ascii_digit() || c == '.' || c == ':' || c == '#') && s.len() < 24
                        {
                            s.push(c);
                        }
                    }
                }
                _ => {}
            }
            self.invalidate(true);
            return;
        }
        match character {
            13 => {
                self.commit_color_edit();
            }
            27 => {
                self.color_edit = None;
            }
            8 => {
                if let Some((_, text)) = &mut self.color_edit {
                    text.pop();
                }
            }
            value if value <= 0x7f => {
                if let Some((_, text)) = &mut self.color_edit {
                    let c = char::from_u32(value).unwrap_or_default();
                    if (c.is_ascii_hexdigit() || (c == '#' && text.is_empty())) && text.len() < 7 {
                        text.push(c.to_ascii_uppercase());
                    }
                }
            }
            _ => {}
        }
        self.invalidate(true);
    }
    fn commit_net_edit(&mut self) -> bool {
        let Some((slot, value)) = self.net_edit.take() else {
            return true;
        };
        let value = value.trim().to_owned();
        let incoming_value = if slot >= 5 && !value.is_empty() {
            value.rsplit_once('#').and_then(|(addr, n)| {
                n.parse::<usize>()
                    .ok()
                    .filter(|n| (1..=4).contains(n))
                    .map(|n| format!("{addr}#{}", n - 1))
            })
        } else {
            None
        };
        let valid = if slot == 4 {
            value.parse::<u16>().is_ok_and(|p| p != 0 && p != 49831)
        } else if slot >= 5 {
            value.is_empty() || incoming_value.as_deref().and_then(net::incoming).is_some()
        } else {
            value.is_empty() || net::address(&value).is_some()
        };
        if !valid {
            self.net_edit = Some((slot, value));
            native::message(
                self.hwnd,
                "Введите IPv4:порт, для входа добавьте #1–#4, или укажите номер порта.",
                "RUSTVBN",
            );
            return false;
        }
        if slot == 4 {
            let port = value.parse().unwrap();
            if self.cfg.net.port != port {
                let running = self.net_service.take().is_some();
                self.cfg.net.port = port;
                if running {
                    self.start_net();
                }
            }
        } else if slot >= 5 {
            let i = slot - 5;
            self.cfg.net.incoming[i] = incoming_value.unwrap_or_default();
            if self.vbn {
                if let Some(route) = self.cfg.routes.get_mut(i) {
                    if self.cfg.net.incoming[i].is_empty() {
                        route.source = SourceKind::Device;
                        route.device = -2;
                        route.params.enabled = false;
                    } else {
                        route.source = SourceKind::Network;
                        route.params.enabled = true;
                        route.params.mute = false;
                    }
                }
            }
            self.changed();
            self.restart();
        } else {
            self.cfg.net.targets[slot] = value;
            if self.cfg.net.targets[slot].is_empty() {
                self.cfg.net.send[slot] = false;
            }
        }
        self.changed();
        true
    }
    fn start_net(&mut self) {
        self.shared.net.configure(&self.cfg.net);
        match net::Service::start(self.shared.net.clone(), self.cfg.net.port) {
            Ok(service) => {
                if !service.discovery_available {
                    self.event("RUSTVBN: discovery unavailable; use IP and port");
                }
                self.net_service = Some(service);
                self.event("RUSTVBN service started");
            }
            Err(e) => {
                self.event(&format!("VBN: {e}"));
                native::message(self.hwnd, &e, "RUSTVBN");
            }
        }
    }
    fn close_request(&mut self) {
        let close_to_tray = self
            .draft
            .as_ref()
            .map_or(self.cfg.close_to_tray, |settings| settings.close_to_tray);
        if close_to_tray && self.tray_ok {
            self.hide();
        } else {
            self.quit();
        }
    }
    fn tick(&mut self) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_tick).as_secs_f32();
        self.last_tick = now;
        if self.btr_receiver.poll() {
            self.invalidate(true);
        }
        let update_available = updater::has_update();
        if update_available != self.update_indicator {
            self.update_indicator = update_available;
            self.invalidate(true);
        }
        if self.vbn && self.page == Page::Main {
            let stats = self.shared.net.stats();
            if stats != self.last_net_stats {
                self.last_net_stats = stats;
                self.invalidate(true);
            }
        }
        let decay = 0.82_f32.powf((elapsed / 0.033).clamp(0., 10.));
        if self.peer_poll.elapsed().as_millis() >= 500
            && self.pressed.is_none()
            && (self.popup.is_none()
                || matches!(
                    self.popup,
                    Some(Pop::NetPeer(_) | Pop::NetTarget(_) | Pop::NetSearch(_))
                ))
        {
            let peers = self.shared.net.peers();
            if peers != self.peers {
                self.peers = peers;
                self.invalidate(true);
            }
            self.peer_poll = Instant::now();
        }
        if self.vbn && self.visible && self.page == Page::Main && matches!(self.lcd_mode, 1 | 2 | 5)
        {
            self.game.tick_mode(elapsed, self.lcd_mode);
        }
        let lcd_frame = self.started_at.elapsed().as_millis() as u64
            / if matches!(self.lcd_mode, 1 | 2 | 5) {
                16
            } else {
                80
            };
        if self.wide() && self.visible && self.lcd_mode != 4 && lcd_frame != self.last_lcd_frame {
            self.last_lcd_frame = lcd_frame;
            self.invalidate(false);
        }
        if let Some(mut a) = self.layout_anim {
            let progress = (a.start.elapsed().as_secs_f32() / 0.68).clamp(0., 1.);
            let t = smoother((progress / 0.65).min(1.));
            let lerp = |x: i32, y: i32| (x as f32 + (y - x) as f32 * t).round() as i32;
            let l = lerp(a.from.l, a.to.l);
            let top = lerp(a.from.t, a.to.t);
            let r = lerp(a.from.r, a.to.r);
            let b = lerp(a.from.b, a.to.b);
            if progress < 0.65 {
                unsafe {
                    SetWindowPos(self.hwnd, 0, l, top, r - l, b - top, 0x0014);
                }
            } else if !a.resized {
                unsafe {
                    SetWindowPos(
                        self.hwnd,
                        0,
                        a.to.l,
                        a.to.t,
                        a.to.r - a.to.l,
                        a.to.b - a.to.t,
                        0x0014,
                    );
                }
                a.resized = true;
                self.layout_anim = Some(a);
            }
            self.invalidate(false);
            if progress >= 1. {
                self.layout_anim = None;
            }
        }
        if self.fader_anim.is_some() {
            if self
                .fader_anim
                .is_some_and(|(t, _, _)| t.elapsed().as_millis() >= 420)
            {
                self.fader_anim = None;
            }
            self.volume_frame = true;
            self.invalidate(false);
        }
        if self.dial_anim.is_some() {
            if self
                .dial_anim
                .is_some_and(|(t, _, _)| t.elapsed().as_millis() >= 420)
            {
                self.dial_anim = None;
            }
            self.volume_frame = true;
            self.invalidate(false);
        }
        if self.mixer_anim.is_some() {
            if self
                .mixer_anim
                .is_some_and(|(t, _, _)| t.elapsed().as_millis() >= 320)
            {
                self.mixer_anim = None;
            }
            self.mixer_frame = true;
            self.invalidate(false);
        }
        self.poll_audio_activity();
        if self.popup == Some(Pop::Applications)
            && self.audio_scan_at.elapsed().as_millis() >= 500
            && self.pressed.is_none()
        {
            self.refresh_audio_apps();
        }
        if self.engine.as_ref().is_some_and(|e| e.finished()) {
            let e = self.engine.take().unwrap();
            e.stop();
            self.detail = self.shared.status.lock().unwrap().clone();
            self.status = if self.detail == "stopped" {
                Status::Stopped
            } else {
                Status::AudioError
            };
            if matches!(self.status, Status::AudioError) {
                self.log();
            }
            self.invalidate(true);
        }
        let mut changed = false;
        for i in 0..8 {
            let v = f32::from_bits(self.shared.peaks[i].load(Ordering::Relaxed));
            let next = v.max(self.peaks[i] * decay);
            if (next - self.peaks[i]).abs() > 0.00005 {
                changed = true;
            }
            self.peaks[i] = if next < 0.00001 { 0. } else { next };
        }
        let v = f32::from_bits(self.shared.peak.load(Ordering::Relaxed));
        let next = v.max(self.master_peak * decay);
        if (next - self.master_peak).abs() > 0.00005 {
            changed = true;
        }
        self.master_peak = if next < 0.00001 { 0. } else { next };
        if changed {
            self.invalidate(false);
        }
        if self.save_at.is_some_and(|t| t.elapsed().as_millis() > 700) {
            self.save();
        }
    }
    fn paint(&mut self) {
        unsafe {
            let mut ps: Paint = std::mem::zeroed();
            let dc = BeginPaint(self.hwnd, &mut ps);
            let mut r = R::default();
            GetClientRect(self.hwnd, &mut r);
            let client_w = r.r - r.l;
            let client_h = r.b - r.t;
            // Stretch the cached scene during a manual resize. Rebuild once
            // after the pointer is released.
            if self.window_resize.is_some() {
                self.graphics.blit_scaled(dc, client_w, client_h);
                EndPaint(self.hwnd, &ps);
                return;
            }
            let canvas_w = self.layout_anim.map_or(client_w, |a| a.to.r - a.to.l);
            if self.graphics.resize(dc, canvas_w, client_h) {
                self.dirty = true;
            }
            self.graphics.layout(self.wide(), None);
            if self.dirty {
                let status = self.status_text();
                let base_view = View {
                    cfg: &self.cfg,
                    settings: self.draft.as_ref(),
                    ins: &self.ins,
                    outs: &self.outs,
                    loopbacks: &self.loopbacks,
                    apps: &self.apps,
                    selected: self.selected,
                    net_out_selected: self.net_out_selected,
                    net_focus_out: self.net_focus_out,
                    game: self.game.snapshot(),
                    page: self.page,
                    vbn: self.vbn,
                    btr: self.btr,
                    btr_devices: self.btr_receiver.devices(),
                    btr_message: self.btr_receiver.message(),
                    btr_scroll: self.btr_scroll,
                    fader_volume: self.displayed_volume_for(false),
                    send_volume: self.displayed_volume_for(true),
                    dial_position: self.displayed_dial(false),
                    net_dial_position: self.displayed_dial(true),
                    mixer_visual: Some(self.displayed_mixer()),
                    lcd_mode: self.lcd_mode,
                    lcd_lines: &self.lcd_lines,
                    peers: &self.peers,
                    net_running: self.net_service.is_some(),
                    net_stats: self.shared.net.stats(),
                    net_edit: self.net_edit.as_ref().map(|(i, s)| (*i, s.as_str())),
                    popup: None,
                    popup_scroll: self.scroll,
                    capture: self.capture,
                    color_edit: self.color_edit.as_ref().map(|(i, s)| (*i, s.as_str())),
                    pressed: self.pressed,
                    hover: self.hover,
                    running: self.engine.is_some(),
                    status: &status,
                    icons: self.icons,
                };
                ui::render(
                    &mut self.graphics,
                    &base_view,
                    &mut self.base_hits,
                    &mut self.meters,
                );
                self.dirty = false;
            }
            let status = self.status_text();
            let view = View {
                cfg: &self.cfg,
                settings: self.draft.as_ref(),
                ins: &self.ins,
                outs: &self.outs,
                loopbacks: &self.loopbacks,
                apps: &self.apps,
                selected: self.selected,
                net_out_selected: self.net_out_selected,
                net_focus_out: self.net_focus_out,
                game: self.game.snapshot(),
                page: self.page,
                vbn: self.vbn,
                btr: self.btr,
                btr_devices: self.btr_receiver.devices(),
                btr_message: self.btr_receiver.message(),
                btr_scroll: self.btr_scroll,
                fader_volume: self.displayed_volume_for(false),
                send_volume: self.displayed_volume_for(true),
                dial_position: self.displayed_dial(false),
                net_dial_position: self.displayed_dial(true),
                mixer_visual: Some(self.displayed_mixer()),
                lcd_mode: self.lcd_mode,
                lcd_lines: &self.lcd_lines,
                peers: &self.peers,
                net_running: self.net_service.is_some(),
                net_stats: self.shared.net.stats(),
                net_edit: self.net_edit.as_ref().map(|(i, s)| (*i, s.as_str())),
                popup: self.popup,
                popup_scroll: self.scroll,
                capture: self.capture,
                color_edit: self.color_edit.as_ref().map(|(i, s)| (*i, s.as_str())),
                pressed: self.pressed,
                hover: self.hover,
                running: self.engine.is_some(),
                status: &status,
                icons: self.icons,
            };
            if self.volume_frame && self.vbn && self.page == Page::Main {
                ui::draw_volume(&mut self.graphics, &view, &mut Vec::new(), &mut Vec::new());
            }
            self.volume_frame = false;
            if self.mixer_frame && !self.wide() && self.page == Page::Main {
                ui::draw_mixer_controls(
                    &mut self.graphics,
                    &view,
                    &mut Vec::new(),
                    &mut Vec::new(),
                );
            }
            self.mixer_frame = false;
            ui::draw_meters(
                &mut self.graphics,
                &self.meters,
                self.peaks,
                self.master_peak,
            );
            ui::draw_lcd(
                &mut self.graphics,
                &view,
                self.started_at.elapsed().as_millis() as u64,
            );
            self.hits.clone_from(&self.base_hits);
            ui::draw_popup(&mut self.graphics, &view, &mut self.hits);
            if self.layout_anim.is_some() {
                let progress =
                    (self.layout_anim.unwrap().start.elapsed().as_secs_f32() / 0.68).clamp(0., 1.);
                let alpha =
                    (255. * smoother(((progress - 0.65) / 0.35).clamp(0., 1.))).round() as u8;
                self.graphics.blit_fade(dc, client_w, client_h, alpha);
            } else {
                self.graphics.blit(dc);
            }
            EndPaint(self.hwnd, &ps);
        }
    }
    fn hit(&self, x: i32, y: i32) -> Option<Action> {
        let (x, y) = self.graphics.coords(x, y);
        self.hits
            .iter()
            .rev()
            .find(|h| h.r.contains(x, y))
            .map(|h| h.action)
            .or_else(|| {
                let pop = self.popup?;
                self.base_hits
                    .iter()
                    .rev()
                    .find(|h| {
                        h.r.contains(x, y)
                            && (h.action == Action::Popup(pop)
                                || matches!((pop, h.action),
                        (Pop::NetSearch(i), Action::NetSearch(j)) if i == j)
                                || matches!((pop, h.action),
                        (Pop::Output(i), Action::OutputOn(j)) if i == j))
                    })
                    .map(|h| h.action)
            })
    }
    fn param_value(&self, p: Param) -> f32 {
        if p == Param::Volume && self.vbn && self.net_focus_out {
            return self.cfg.net.send_gain[self.net_out_selected];
        }
        p.value(self.cfg.routes[self.selected].params, self.cfg.master)
    }
    fn set_param(&mut self, p: Param, v: f32) {
        let before = self.param_value(p);
        self.mixer_anim = None;
        if p == Param::Volume {
            self.fader_anim = None;
        }
        if p == Param::Volume && self.vbn && self.net_focus_out {
            self.cfg.net.send_gain[self.net_out_selected] = v.clamp(0., 200.);
        } else {
            p.set(
                &mut self.cfg.routes[self.selected].params,
                &mut self.cfg.master,
                v,
            );
        }
        let after = self.param_value(p);
        if (after - before).abs() > 0.0001 {
            if matches!(p, Param::Volume | Param::Master) {
                self.cue(sound::Cue::Slider(
                    (after / 2.).round().clamp(0., 100.) as u8
                ));
            } else {
                let (lo, hi, _, _) = p.range();
                if sound::detent_step(before, lo, hi) != sound::detent_step(after, lo, hi) {
                    let position = ((after - lo) / (hi - lo) * 100.).round().clamp(0., 100.) as u8;
                    self.cue(sound::Cue::Knob(position));
                }
            }
        }
        self.changed();
    }
    fn down(&mut self, x: i32, y: i32, double: bool) {
        unsafe {
            if self.layout_anim.is_some() {
                return;
            }
            let a = self.hit(x, y);
            if self.net_edit.is_some()
                && !matches!(a, Some(Action::NetEdit(_)))
                && !self.commit_net_edit()
            {
                return;
            }
            if self.popup.is_some() && a.is_none() {
                self.popup = None;
                self.cue(sound::Cue::Click);
                self.invalidate(true);
                return;
            }
            let (logical_x, logical_y) = self.graphics.coords(x, y);
            let left = logical_x < 7;
            let right = logical_x >= if self.wide() { 1493 } else { 993 };
            let top = logical_y < 7;
            let bottom = logical_y >= 853;
            let edges =
                (left as u8) | ((right as u8) << 1) | ((top as u8) << 2) | ((bottom as u8) << 3);
            if a.is_none() && edges != 0 {
                let mut rect = R::default();
                let mut cursor = Point::default();
                GetWindowRect(self.hwnd, &mut rect);
                GetCursorPos(&mut cursor);
                self.window_resize = Some(WindowResize {
                    edges,
                    cursor,
                    rect,
                });
                SetCapture(self.hwnd);
                return;
            }
            if a == Some(Action::SoundVolume) {
                self.sound_drag = true;
                self.set_sound_at(x);
                SetCapture(self.hwnd);
            } else if matches!(a, Some(Action::VbnDial | Action::VbnOutputDial)) {
                let output = a == Some(Action::VbnOutputDial);
                self.net_focus_out = output;
                self.dial_target_out = output;
                let (lx, ly) = self.graphics.coords(x, y);
                let center_x = if output {
                    dial::OUTPUT_X
                } else {
                    dial::INPUT_X
                };
                let angle = dial::angle_at(lx, ly, center_x, dial::SELECTOR_Y);
                let current = if output {
                    self.net_out_selected
                } else {
                    self.selected
                };
                let raw = angle.map(dial::position).unwrap_or(current as f32);
                let index = raw.round() as usize;
                self.dial_drag = Some(dial::Drag {
                    raw,
                    last_angle: angle,
                    moved: false,
                });
                if index != current {
                    self.action(Action::DialSelect(index));
                }
                SetCapture(self.hwnd);
            } else if let Some(p) = match a {
                Some(Action::Knob(p)) => Some(p),
                Some(Action::VbnInputFader) => {
                    self.net_focus_out = false;
                    Some(Param::Volume)
                }
                Some(Action::VbnOutputFader) => {
                    self.net_focus_out = true;
                    Some(Param::Volume)
                }
                _ => None,
            } {
                if double {
                    self.drag = None;
                    ReleaseCapture();
                    self.set_param(p, p.range().3);
                    return;
                }
                if p == Param::Master {
                    let (origin, travel) = if self.wide() {
                        (737.5, 300.)
                    } else {
                        (ui::MASTER_FADER_CENTER, ui::MASTER_FADER_TRAVEL)
                    };
                    let center = origin + self.cfg.master / 200. * travel;
                    let pointer = self.graphics.logical_x(x);
                    // Clicking the track moves the cap there. Grabbing the cap
                    // preserves the point under the pointer while dragging.
                    if (pointer - center).abs() > 12.5 {
                        self.set_param(p, (pointer - origin) / travel * 200.);
                    }
                }
                self.drag = Some(Drag {
                    param: p,
                    x,
                    y,
                    value: self.param_value(p),
                });
                SetCapture(self.hwnd);
            } else if let Some(a) = a {
                self.pressed = Some(a);
                SetCapture(self.hwnd);
                self.invalidate(true);
            }
        }
    }
    fn up(&mut self, x: i32, y: i32) {
        unsafe {
            if self.sound_drag {
                self.sound_drag = false;
                ReleaseCapture();
                return;
            }
            if self.window_resize.take().is_some() {
                ReleaseCapture();
                self.invalidate(true);
                return;
            }
            if let Some(drag) = self.dial_drag.take() {
                if drag.moved {
                    let index = if self.dial_target_out {
                        self.net_out_selected
                    } else {
                        self.selected
                    };
                    self.dial_anim = Some((Instant::now(), dial::magnetic(drag.raw), index as f32));
                    self.invalidate(true);
                }
                ReleaseCapture();
                return;
            }
            if self.drag.take().is_some() {
                ReleaseCapture();
                return;
            }
            let a = self.pressed.take();
            ReleaseCapture();
            if let Some(a) = a {
                if self.hit(x, y) == Some(a) {
                    self.action(a);
                }
                self.invalidate(true);
            }
        }
    }
    fn motion(&mut self, x: i32, y: i32) {
        if self.sound_drag {
            self.set_sound_at(x);
            return;
        }
        if self.drag.is_none() && self.dial_drag.is_none() && self.window_resize.is_none() {
            if !self.tracking_mouse {
                let mut track = MouseTrack {
                    size: std::mem::size_of::<MouseTrack>() as u32,
                    flags: 2,
                    hwnd: self.hwnd,
                    time: 0,
                };
                self.tracking_mouse = unsafe { TrackMouseEvent(&mut track) != 0 };
            }
            let hover = self.hit(x, y);
            if hover != self.hover {
                self.hover = hover;
                self.invalidate(true);
            }
        }
        if let Some(mut drag) = self.dial_drag {
            let (lx, ly) = self.graphics.coords(x, y);
            let output = self.dial_target_out;
            let center_x = if output {
                dial::OUTPUT_X
            } else {
                dial::INPUT_X
            };
            if let Some(angle) = dial::angle_at(lx, ly, center_x, dial::SELECTOR_Y) {
                if let Some(previous) = drag.last_angle {
                    let delta = dial::delta(previous, angle);
                    if delta.abs() > 0.15 {
                        drag.raw = (drag.raw + delta * 3. / 270.).clamp(0., 3.);
                        drag.moved = true;
                        let current = if output {
                            self.net_out_selected
                        } else {
                            self.selected
                        };
                        let index = dial::detent(drag.raw, current);
                        if index != current {
                            self.action(Action::DialSelect(index));
                        }
                        self.dial_anim = None;
                    }
                }
                drag.last_angle = Some(angle);
            } else {
                drag.last_angle = None;
            }
            self.dial_drag = Some(drag);
            self.invalidate(true);
            return;
        }
        if let Some(resize) = self.window_resize {
            unsafe {
                let mut cursor = Point::default();
                GetCursorPos(&mut cursor);
                let dx = cursor.x - resize.cursor.x;
                let dy = cursor.y - resize.cursor.y;
                let mut left = resize.rect.l;
                let mut top = resize.rect.t;
                let mut right = resize.rect.r;
                let mut bottom = resize.rect.b;
                if resize.edges & 1 != 0 {
                    left += dx;
                }
                if resize.edges & 2 != 0 {
                    right += dx;
                }
                if resize.edges & 4 != 0 {
                    top += dy;
                }
                if resize.edges & 8 != 0 {
                    bottom += dy;
                }
                const MIN_WIDTH: i32 = 550;
                const MIN_HEIGHT: i32 = 473;
                if right - left < MIN_WIDTH {
                    if resize.edges & 1 != 0 {
                        left = right - MIN_WIDTH;
                    } else {
                        right = left + MIN_WIDTH;
                    }
                }
                if bottom - top < MIN_HEIGHT {
                    if resize.edges & 4 != 0 {
                        top = bottom - MIN_HEIGHT;
                    } else {
                        bottom = top + MIN_HEIGHT;
                    }
                }
                SetWindowPos(self.hwnd, 0, left, top, right - left, bottom - top, 0x0014);
            }
            return;
        }
        if let Some(d) = self.drag {
            let (_, _, step, _) = d.param.range();
            if d.param == Param::Master {
                let dx = (x - d.x) as f32 / self.graphics.horizontal_scale();
                let travel = if self.wide() {
                    300.
                } else {
                    ui::MASTER_FADER_TRAVEL
                };
                let value = (d.value + dx / travel * 200.).clamp(0., 200.);
                if (value - self.param_value(d.param)).abs() >= 0.49 {
                    self.set_param(d.param, value);
                }
                return;
            }
            if d.param == Param::Volume {
                let dy = (d.y - y) as f32 / self.graphics.vertical_scale();
                let travel = if self.wide() { 242. } else { 207. };
                let value =
                    ui::volume_at((ui::volume_position(d.value) + dy / travel).clamp(0., 1.));
                if (value - self.param_value(d.param)).abs() > 0.0001 {
                    self.set_param(d.param, value);
                }
                return;
            }
            let delta = match d.param {
                Param::Master => unreachable!(),
                Param::Volume => (d.y - y) as f32 / 3.,
                _ => (d.y - y) as f32 / 3.,
            };
            let v = d.value + delta * step;
            if (v - self.param_value(d.param)).abs() >= step * 0.49 {
                self.set_param(d.param, v);
            }
        }
    }
    fn wheel(&mut self, x: i32, y: i32, delta: i32) {
        self.wheel += delta;
        let steps = self.wheel / 120;
        self.wheel %= 120;
        if steps == 0 {
            return;
        }
        if let Some(p) = self.popup {
            let v = self.view("");
            let n = ui::choices(&v, p).len();
            let max = n.saturating_sub(ui::popup_capacity(p));
            self.scroll = (self.scroll as i32 - steps).clamp(0, max as i32) as usize;
            self.invalidate(true);
        } else if self.hit(x, y) == Some(Action::SoundVolume) {
            let volume = self.draft.as_ref().map_or(0, |c| c.ui_sound.volume);
            self.set_sound_volume((volume as i32 + steps * 5).clamp(0, 100) as u8);
        } else if let Some(p) = match self.hit(x, y) {
            Some(Action::Knob(p)) => Some(p),
            Some(Action::VbnInputFader) => {
                self.net_focus_out = false;
                Some(Param::Volume)
            }
            Some(Action::VbnOutputFader) => {
                self.net_focus_out = true;
                Some(Param::Volume)
            }
            _ => None,
        } {
            if p == Param::Volume {
                let pos = ui::volume_position(self.param_value(p));
                self.set_param(p, ui::volume_at((pos + steps as f32 / 200.).clamp(0., 1.)));
            } else {
                self.set_param(p, self.param_value(p) + steps as f32 * p.range().2);
            }
        } else if matches!(
            self.hit(x, y),
            Some(Action::VbnDial | Action::VbnOutputDial)
        ) {
            let output = self.hit(x, y) == Some(Action::VbnOutputDial);
            self.net_focus_out = output;
            self.dial_target_out = output;
            let current = if output {
                self.net_out_selected
            } else {
                self.selected
            };
            let index = (current as i32 + steps).clamp(0, 3) as usize;
            if index != current {
                self.action(Action::DialSelect(index));
            }
        }
    }
    fn settings(&mut self) {
        if self.page == Page::Main {
            self.draft = Some(self.cfg.clone());
            self.page = Page::General;
        } else {
            self.draft = None;
            self.page = Page::Main;
            self.capture = None;
            self.register();
            self.set_icon(self.cfg.icon_style);
        }
        self.popup = None;
        self.invalidate(true);
    }
    fn action(&mut self, a: Action) {
        let dial_select = matches!(a, Action::DialSelect(_));
        let a = match a {
            Action::DialSelect(i) if self.vbn && self.net_focus_out => Action::NetOutSelect(i),
            other => other,
        };
        let was_wide = self.wide();
        let previous_popup = self.popup;
        let previous_selected = self.selected;
        let toggle_popup = matches!((previous_popup, a),
            (Some(p), Action::Popup(q)) if p == q)
            || matches!((previous_popup, a),
                (Some(Pop::NetSearch(i)), Action::NetSearch(j)) if i == j)
            || matches!((previous_popup, a),
                (Some(Pop::Output(i)), Action::OutputOn(j)) if i == j);
        if toggle_popup {
            self.popup = None;
            self.cue(sound::Cue::Click);
            self.invalidate(true);
            return;
        }
        match a {
            Action::Select(i) | Action::DialSelect(i) if i < if self.vbn { 4 } else { 8 } => {
                let from = self.displayed_mixer();
                let old_volume = self.displayed_volume_for(false);
                let old_dial = self.displayed_dial(false);
                let focus_changed = self.vbn && self.net_focus_out;
                let added = i >= self.cfg.routes.len();
                while self.cfg.routes.len() <= i {
                    let mut params = Params::default();
                    params.enabled = self.cfg.routes.len() == i;
                    self.cfg.routes.push(Route {
                        source: SourceKind::Device,
                        device: -2,
                        loopback: -1,
                        process_id: 0,
                        process_name: String::new(),
                        params,
                    });
                }
                if self.vbn && (i != self.selected || focus_changed) {
                    self.fader_anim =
                        Some((Instant::now(), old_volume, self.cfg.routes[i].params.volume));
                    self.dial_anim = Some((Instant::now(), old_dial, i as f32));
                }
                let changed = i != self.selected || focus_changed;
                if self.vbn {
                    self.net_focus_out = false;
                }
                self.selected = i;
                if changed {
                    self.animate_mixer_from(from);
                }
                if added {
                    self.changed();
                    self.register();
                    self.restart();
                }
            }
            Action::NetOutSelect(i) if self.vbn && i < 4 => {
                if !self.net_focus_out || self.net_out_selected != i {
                    let volume = self.displayed_volume_for(true);
                    let dial = self.displayed_dial(true);
                    self.net_focus_out = true;
                    self.net_out_selected = i;
                    self.fader_anim = Some((Instant::now(), volume, self.cfg.net.send_gain[i]));
                    self.dial_anim = Some((Instant::now(), dial, i as f32));
                }
            }
            Action::Vbn(on) => {
                self.btr = false;
                self.switch_mixer(on);
                self.popup = None;
                self.fader_anim = None;
                self.dial_anim = None;
                self.mixer_anim = None;
                self.event(if on {
                    "RUSTVBN view opened"
                } else {
                    "RUST MIX view opened"
                });
            }
            Action::ReturnMixer => {
                self.btr = false;
                if self.page != Page::Main {
                    self.draft = None;
                    self.color_edit = None;
                    self.page = Page::Main;
                    self.capture = None;
                    self.popup = None;
                    self.register();
                    self.set_icon(self.cfg.icon_style);
                }
                self.switch_mixer(false);
                self.fader_anim = None;
                self.dial_anim = None;
                self.mixer_anim = None;
            }
            Action::Btr(on) => {
                self.btr = on;
                self.page = Page::Main;
                self.popup = None;
                self.capture = None;
                self.btr_scroll = 0;
                if on {
                    self.btr_receiver.refresh();
                }
                self.event(if on {
                    "BTR receiver opened"
                } else {
                    "RUST MIX view opened"
                });
            }
            Action::BtrRefresh => self.btr_receiver.refresh(),
            Action::BtrPair => native::open_url("ms-settings:bluetooth"),
            Action::BtrSoundSettings => native::open_url("ms-settings:sound"),
            Action::BtrToggle(index) => {
                if self.btr_receiver.devices().get(index).is_some() {
                    self.btr_receiver.toggle(index);
                }
            }
            Action::BtrScroll(delta) => {
                let max = self.btr_receiver.devices().len().saturating_sub(4);
                self.btr_scroll = (self.btr_scroll as i32 + delta).clamp(0, max as i32) as usize;
            }
            Action::NetService => {
                if self.net_service.is_some() {
                    self.net_service.take();
                    self.peers.clear();
                    self.event("RUSTVBN service stopped");
                } else {
                    self.start_net();
                }
            }
            Action::NetSearch(slot) => {
                if self.net_service.is_none() {
                    self.start_net();
                }
                if self.net_service.is_some() {
                    self.peers = self.shared.net.peers();
                    self.popup = Some(Pop::NetSearch(slot));
                    self.scroll = 0;
                }
            }
            Action::NetEdit(slot) => {
                if self.net_edit.as_ref().is_some_and(|(i, _)| *i == slot) {
                    self.commit_net_edit();
                } else {
                    if self.net_edit.is_some() && !self.commit_net_edit() {
                        return;
                    }
                    let value = if slot == 4 {
                        self.cfg.net.port.to_string()
                    } else if slot >= 5 {
                        net::incoming(&self.cfg.net.incoming[slot - 5])
                            .map(|(a, n)| format!("{a}#{}", n + 1))
                            .unwrap_or_default()
                    } else {
                        self.cfg.net.targets[slot].clone()
                    };
                    self.net_edit = Some((slot, value));
                }
            }
            Action::NetInput(slot) if self.vbn && slot < 4 => {
                if self.selected != slot || self.net_focus_out {
                    let volume = self.displayed_volume_for(false);
                    let dial = self.displayed_dial(false);
                    self.net_focus_out = false;
                    self.selected = slot;
                    self.fader_anim =
                        Some((Instant::now(), volume, self.cfg.routes[slot].params.volume));
                    self.dial_anim = Some((Instant::now(), dial, slot as f32));
                }
                let params = &mut self.cfg.routes[slot].params;
                if !params.enabled || params.mute {
                    params.enabled = true;
                    params.mute = false;
                } else {
                    params.enabled = false;
                }
                self.changed();
                self.restart();
            }
            Action::NetSend(slot) => {
                if self.net_out_selected != slot || !self.net_focus_out {
                    let volume = self.displayed_volume_for(true);
                    let dial = self.displayed_dial(true);
                    self.net_focus_out = true;
                    self.net_out_selected = slot;
                    self.fader_anim = Some((Instant::now(), volume, self.cfg.net.send_gain[slot]));
                    self.dial_anim = Some((Instant::now(), dial, slot as f32));
                }
                if !self.cfg.net.send[slot] && net::address(&self.cfg.net.targets[slot]).is_none() {
                    self.net_edit = Some((slot, self.cfg.net.targets[slot].clone()));
                } else {
                    self.cfg.net.send[slot] = !self.cfg.net.send[slot];
                    self.changed();
                }
            }
            Action::Lcd | Action::LcdBack => {
                self.lcd_mode = lcd_step(self.lcd_mode, a == Action::LcdBack);
                self.game.reset();
                self.invalidate(false);
            }
            Action::ResetSection(section) => {
                if let Some(c) = &mut self.draft {
                    let d = Config::default();
                    if section == 1 {
                        c.custom_palette = None;
                    } else {
                        c.language = d.language;
                        c.theme = d.theme;
                        c.icon_style = d.icon_style;
                        c.custom_palette = None;
                        c.audio = d.audio;
                        c.cables = d.cables;
                        c.autostart = d.autostart;
                        c.close_to_tray = d.close_to_tray;
                        c.bindings = d.bindings;
                        c.binding_enabled = d.binding_enabled;
                    }
                }
            }
            Action::Popup(p) => {
                if p == Pop::Applications {
                    self.refresh_audio_apps();
                }
                self.popup = Some(p);
                self.scroll = 0;
            }
            Action::Choose(index) => {
                if let Some(p) = self.popup.take() {
                    let choices = ui::choices(&self.view(""), p);
                    if let Some((id, _)) = choices.get(index) {
                        let id = *id;
                        match p {
                            Pop::Input => {
                                self.clear_selected_network_input();
                                let route = &mut self.cfg.routes[self.selected];
                                route.source = SourceKind::Device;
                                route.device = id;
                                self.changed();
                                self.restart();
                            }
                            Pop::Loopback => {
                                self.clear_selected_network_input();
                                let route = &mut self.cfg.routes[self.selected];
                                route.source = SourceKind::Loopback;
                                route.loopback = id;
                                self.changed();
                                self.restart();
                            }
                            Pop::Applications => {
                                self.clear_selected_network_input();
                                if let Some(app) = self.apps.iter().find(|app| app.pid as i32 == id)
                                {
                                    let route = &mut self.cfg.routes[self.selected];
                                    route.source = SourceKind::Application;
                                    route.process_id = app.pid;
                                    route.process_name = app.name.clone();
                                    self.changed();
                                    self.restart();
                                }
                            }
                            Pop::NetPeer(slot) => {
                                if !self.vbn || slot >= 4 {
                                    return;
                                }
                                if id == -9999 {
                                    return;
                                }
                                let route = &mut self.cfg.routes[slot];
                                if id < 0 {
                                    let device = if id == -2 {
                                        -2
                                    } else if id == -1000 {
                                        -1
                                    } else {
                                        let n = (-1001 - id) as usize;
                                        let Some((device, _)) = self.ins.get(n) else {
                                            return;
                                        };
                                        *device
                                    };
                                    self.cfg.net.incoming[slot].clear();
                                    route.source = SourceKind::Device;
                                    route.device = device;
                                    route.params.enabled = device != -2;
                                    route.params.mute = false;
                                } else {
                                    let Some(peer) = self.peers.get(id as usize / 4) else {
                                        return;
                                    };
                                    self.cfg.net.incoming[slot] =
                                        format!("{}#{}", peer.addr, id as usize % 4);
                                    route.source = SourceKind::Network;
                                    route.params.enabled = true;
                                    route.params.mute = false;
                                }
                                self.changed();
                                self.restart();
                            }
                            Pop::NetTarget(slot) | Pop::NetSearch(slot) => {
                                self.cfg.net.targets[slot] = if id < 0 {
                                    String::new()
                                } else if let Some(peer) = self.peers.get(id as usize) {
                                    peer.addr.to_string()
                                } else {
                                    return;
                                };
                                if id < 0 {
                                    self.cfg.net.send[slot] = false;
                                }
                                self.changed();
                            }
                            Pop::NetSource(slot) if slot < 4 && (0..4).contains(&id) => {
                                self.cfg.net.send_source[slot] = id as usize;
                                self.changed();
                            }
                            Pop::NetSource(_) => {}
                            Pop::Output(i) => {
                                if id == -2
                                    || !self
                                        .cfg
                                        .outputs
                                        .iter()
                                        .enumerate()
                                        .any(|(j, &v)| j != i && v == id)
                                {
                                    self.cfg.outputs[i] = id;
                                    if id != -2 {
                                        self.remembered[i] = id;
                                    }
                                    self.changed();
                                    self.restart();
                                }
                            }
                            Pop::Language => {
                                if let Some(c) = &mut self.draft {
                                    c.language = id as usize;
                                }
                            }
                            Pop::Driver => {
                                if let Some(c) = &mut self.draft {
                                    c.audio.driver = id as u8;
                                }
                            }
                            Pop::Buffer => {
                                if let Some(c) = &mut self.draft {
                                    c.audio.buffer_ms = id as u32;
                                }
                            }
                            Pop::Rate => {
                                if let Some(c) = &mut self.draft {
                                    c.audio.rate = id as u32;
                                }
                            }
                        }
                    }
                }
            }
            Action::ScrollPopup(delta) => {
                if let Some(p) = self.popup {
                    let n = ui::choices(&self.view(""), p)
                        .len()
                        .saturating_sub(ui::popup_capacity(p));
                    self.scroll = (self.scroll as i32 + delta).clamp(0, n as i32) as usize;
                }
            }
            Action::Settings => self.settings(),
            Action::Update => updater::start_install(self.hwnd),
            Action::Support(index) => {
                let url = match index {
                    0 => "https://boosty.to/qeniyt/donate",
                    1 => "https://ko-fi.com/qeniyt",
                    _ => "https://github.com/grtgee/Rust-Mix",
                };
                native::open_url(url);
            }
            Action::Page(p) => {
                self.page = p;
                self.popup = None;
                self.capture = None;
                self.register();
            }
            Action::Enable => {
                let p = &mut self.cfg.routes[self.selected].params;
                p.enabled = !p.enabled;
                self.changed();
                self.restart();
            }
            Action::Mute => {
                let p = &mut self.cfg.routes[self.selected].params;
                let enable = self.vbn && !p.enabled;
                if enable {
                    p.enabled = true;
                    p.mute = false;
                } else {
                    p.mute = !p.mute;
                }
                self.changed();
                if enable {
                    self.restart();
                }
            }
            Action::Gate => {
                let from = self.displayed_mixer();
                let p = &mut self.cfg.routes[self.selected].params;
                p.gate = !p.gate;
                self.animate_mixer_from(from);
                self.changed();
            }
            Action::Eq => {
                let from = self.displayed_mixer();
                let p = &mut self.cfg.routes[self.selected].params;
                p.eq = !p.eq;
                self.animate_mixer_from(from);
                self.changed();
            }
            Action::Comp => {
                let from = self.displayed_mixer();
                let p = &mut self.cfg.routes[self.selected].params;
                p.comp = !p.comp;
                self.animate_mixer_from(from);
                self.changed();
            }
            Action::OutputOn(i) => {
                if self.cfg.outputs[i] != -2 {
                    self.remembered[i] = self.cfg.outputs[i];
                    self.cfg.outputs[i] = -2;
                    self.changed();
                    self.restart();
                } else if self.remembered[i] != -2
                    && !self.cfg.outputs.contains(&self.remembered[i])
                {
                    self.cfg.outputs[i] = self.remembered[i];
                    self.changed();
                    self.restart();
                } else {
                    self.popup = Some(Pop::Output(i));
                    self.scroll = 0;
                }
            }
            Action::Run => {
                if self.engine.is_some() {
                    self.stop()
                } else {
                    self.start()
                }
            }
            Action::MasterMute => self.toggle_master(),
            Action::Theme(i) => {
                if let Some(c) = &mut self.draft {
                    c.theme = i;
                    c.custom_palette = None;
                }
            }
            Action::Icon(i) if i < config::ICON_COUNT => {
                if let Some(c) = &mut self.draft {
                    c.icon_style = i;
                }
                self.set_icon(i);
            }
            Action::SourceMode => {
                self.clear_selected_network_input();
                let route = &mut self.cfg.routes[self.selected];
                route.source = match route.source {
                    SourceKind::Device => SourceKind::Loopback,
                    SourceKind::Loopback => SourceKind::Application,
                    SourceKind::Application => SourceKind::Device,
                    SourceKind::Network => SourceKind::Device,
                };
                self.popup = None;
                self.color_edit = None;
                self.changed();
                self.restart();
            }
            Action::Color(i) if i < 10 => {
                if !self.commit_color_edit() {
                    return;
                }
                self.color_edit = None;
                if let Some(c) = &mut self.draft {
                    let mut colors = c
                        .custom_palette
                        .unwrap_or_else(|| palette(c.theme).colors());
                    if let Some(color) = choose_color(self.hwnd, colors[i]) {
                        colors[i] = color;
                        c.custom_palette = Some(colors);
                    }
                }
            }
            Action::EditColor(i) if i < 10 => {
                if !self.commit_color_edit() {
                    return;
                }
                if let Some(c) = &self.draft {
                    let colors = c
                        .custom_palette
                        .unwrap_or_else(|| palette(c.theme).colors());
                    let color = colors[i];
                    self.color_edit = Some((
                        i,
                        format!(
                            "#{:02X}{:02X}{:02X}",
                            color & 255,
                            (color >> 8) & 255,
                            (color >> 16) & 255
                        ),
                    ));
                }
            }
            Action::Minimize => unsafe {
                ShowWindow(self.hwnd, 6);
            },
            Action::Close => self.close_request(),
            Action::CopyTheme => {
                if let Some(c) = &self.draft {
                    let colors = c
                        .custom_palette
                        .unwrap_or_else(|| palette(c.theme).colors());
                    let _ = clipboard_set(&config::encode_palette(&colors));
                }
            }
            Action::PasteTheme => {
                if let (Some(c), Some(code)) = (&mut self.draft, clipboard_get()) {
                    match config::decode_palette(&code) {
                        Ok(colors) => c.custom_palette = Some(colors),
                        Err(_) => native::message(
                            self.hwnd,
                            self.text(T::CodeInvalid),
                            self.text(T::Theme),
                        ),
                    }
                }
            }
            Action::ImportTheme => {
                if let Some(path) = pick_theme_file(self.hwnd, false) {
                    match std::fs::read_to_string(path)
                        .map_err(|e| e.to_string())
                        .and_then(|s| config::decode_palette(&s))
                    {
                        Ok(colors) => {
                            if let Some(c) = &mut self.draft {
                                c.custom_palette = Some(colors);
                            }
                        }
                        Err(_) => native::message(
                            self.hwnd,
                            self.text(T::CodeInvalid),
                            self.text(T::Theme),
                        ),
                    }
                }
            }
            Action::ExportTheme => {
                if let (Some(path), Some(c)) = (pick_theme_file(self.hwnd, true), &self.draft) {
                    let colors = c
                        .custom_palette
                        .unwrap_or_else(|| palette(c.theme).colors());
                    if let Err(e) = std::fs::write(path, config::encode_palette(&colors)) {
                        native::message(self.hwnd, &e.to_string(), self.text(T::Theme));
                    }
                }
            }
            Action::Autostart => {
                if let Some(c) = &mut self.draft {
                    c.autostart = !c.autostart;
                }
            }
            Action::TrayClose => {
                if let Some(c) = &mut self.draft {
                    c.close_to_tray = !c.close_to_tray;
                }
            }
            Action::SoundToggle => {
                if self.draft.as_ref().is_some_and(|c| c.ui_sound.enabled) {
                    self.cue(sound::Cue::Switch);
                }
                if let Some(c) = &mut self.draft {
                    c.ui_sound.enabled = !c.ui_sound.enabled;
                }
                if self.draft.as_ref().is_some_and(|c| c.ui_sound.enabled) {
                    self.cue(sound::Cue::Switch);
                }
            }
            Action::SoundTest => self.cue(sound::Cue::Switch),
            Action::Cable(i) if i < 3 => {
                if let Some(c) = &mut self.draft {
                    c.cables[i] = !c.cables[i];
                }
            }
            Action::Bind(i) => {
                keys::unregister(self.hwnd);
                self.capture = Some(i);
            }
            Action::ToggleBind(i) => {
                if let Some(c) = &mut self.draft {
                    if c.bindings[i].is_none() {
                        keys::unregister(self.hwnd);
                        self.capture = Some(i);
                    } else {
                        c.binding_enabled[i] = !c.binding_enabled[i];
                    }
                }
            }
            Action::ClearBind(i) => {
                self.capture = None;
                if let Some(c) = &mut self.draft {
                    c.bindings[i] = None;
                    c.binding_enabled[i] = false;
                }
                self.register();
            }
            Action::Cancel => {
                self.draft = None;
                self.color_edit = None;
                self.page = Page::Main;
                self.capture = None;
                self.popup = None;
                self.register();
                self.set_icon(self.cfg.icon_style);
            }
            Action::Reset => {
                if let Some(c) = &mut self.draft {
                    let d = Config::default();
                    if self.page == Page::Theme {
                        c.custom_palette = None;
                    } else if self.page == Page::Hotkeys {
                        c.bindings = d.bindings;
                        c.binding_enabled = d.binding_enabled;
                    } else {
                        c.language = d.language;
                        c.theme = d.theme;
                        c.icon_style = d.icon_style;
                        c.audio = d.audio;
                        c.cables = d.cables;
                        c.autostart = d.autostart;
                        c.close_to_tray = d.close_to_tray;
                        self.set_icon(d.icon_style);
                    }
                    self.capture = None;
                    self.register();
                }
            }
            Action::Save => {
                if self.commit_color_edit() {
                    self.apply_settings();
                }
            }
            _ => {}
        }
        let cue = match a {
            Action::Lcd | Action::LcdBack => Some(sound::Cue::Screen),
            Action::DialSelect(_) if previous_selected != self.selected => Some(sound::Cue::Knob(
                (self.selected as f32 * 100. / 3.).round() as u8,
            )),
            Action::NetOutSelect(_) if dial_select => Some(sound::Cue::Knob(
                (self.net_out_selected as f32 * 100. / 3.).round() as u8,
            )),
            Action::NetOutSelect(_) => Some(sound::Cue::Click),
            Action::Select(_) => Some(sound::Cue::Click),
            Action::Popup(_)
            | Action::Choose(_)
            | Action::SourceMode
            | Action::Settings
            | Action::Update
            | Action::Support(_)
            | Action::Page(_)
            | Action::Vbn(_)
            | Action::Btr(_)
            | Action::BtrRefresh
            | Action::BtrPair
            | Action::BtrSoundSettings
            | Action::BtrToggle(_)
            | Action::BtrScroll(_)
            | Action::ReturnMixer
            | Action::NetSearch(_)
            | Action::OutputOn(_)
            | Action::Run
            | Action::Minimize
            | Action::Close
            | Action::Mute
            | Action::Enable
            | Action::Save
            | Action::Cancel
            | Action::Reset
            | Action::ResetSection(_)
            | Action::Theme(_)
            | Action::Icon(_)
            | Action::CopyTheme
            | Action::PasteTheme
            | Action::ImportTheme
            | Action::ExportTheme
            | Action::Bind(_)
            | Action::ClearBind(_) => Some(sound::Cue::Click),
            Action::Gate
            | Action::Eq
            | Action::Comp
            | Action::NetInput(_)
            | Action::NetSend(_)
            | Action::Cable(_)
            | Action::Autostart
            | Action::TrayClose
            | Action::ToggleBind(_)
            | Action::NetService => Some(sound::Cue::Switch),
            _ => None,
        };
        if let Some(cue) = cue {
            self.cue(cue);
        }
        if was_wide != self.wide() {
            self.animate_layout(self.wide());
        }
        self.invalidate(true);
    }
    fn apply_settings(&mut self) {
        let Some(mut c) = self.draft.take() else {
            return;
        };
        // The mixer and tray remain live while settings are open.
        c.vbn_mixer = self.cfg.vbn_mixer.clone();
        c.routes = self.cfg.routes.clone();
        c.outputs = self.cfg.outputs;
        c.master = self.cfg.master;
        c.master_mute = self.cfg.master_mute;
        if !keys::unique(&c.active_bindings())
            || !keys::register(self.hwnd, &c.active_bindings(), self.cfg.routes.len())
        {
            self.draft = Some(c);
            self.status = Status::Conflict;
            self.register();
            return;
        }
        // Rewrite the Run entry on every save so moving/replacing the app
        // repairs a stale startup path even when the checkbox stays enabled.
        if let Err(e) = native::autostart(c.autostart) {
            self.detail = e;
            self.log();
            self.status = Status::ConfigError;
            self.draft = Some(c);
            self.register();
            return;
        }
        let audio_changed = c.audio != self.cfg.audio;
        if c.audio.driver != self.cfg.audio.driver {
            let (ins, outs) = config::device_lists(c.audio.driver);
            for r in &mut c.routes {
                r.device = config::remap(r.device, &self.ins, &ins);
            }
            for o in &mut c.outputs {
                *o = config::remap(*o, &self.outs, &outs);
            }
            for r in &mut c.vbn_mixer.routes {
                r.device = config::remap(r.device, &self.ins, &ins);
            }
            for o in &mut c.vbn_mixer.outputs {
                *o = config::remap(*o, &self.outs, &outs);
            }
            self.ins = ins;
            self.outs = outs;
            self.loopbacks = crate::wasapi::devices(false);
        }
        self.cfg = c;
        self.draft = Some(self.cfg.clone());
        self.capture = None;
        self.popup = None;
        self.status = if self.engine.is_some() {
            Status::Running
        } else {
            Status::Ready
        };
        self.changed();
        self.save();
        if audio_changed {
            self.restart();
            self.restart_other();
        }
    }
    fn set_icon(&mut self, index: usize) {
        let index = index.min(config::ICON_COUNT - 1);
        self.icon = self.icons[index];
        self.graphics.set_app_icon(native::icon(index));
        native::set_window_icon(self.hwnd, self.icon);
        if self.tray_ok {
            tray(self.hwnd, self.icon, false);
            self.tray_ok = tray(self.hwnd, self.icon, true);
        }
        self.invalidate(true);
    }
    fn game_key(&mut self, key: u32, repeated: bool) -> bool {
        if !self.vbn
            || self.page != Page::Main
            || !matches!(self.lcd_mode, 1 | 2 | 5)
            || self.popup.is_some()
            || self.capture.is_some()
            || self.color_edit.is_some()
            || self.net_edit.is_some()
            || unsafe { GetKeyState(0x11) < 0 || GetKeyState(0x12) < 0 }
        {
            return false;
        }
        match self.lcd_mode {
            1 => match key {
                0x20 | 0x57 | 0x26 => {
                    if !repeated {
                        self.game.flap();
                    }
                }
                _ => return false,
            },
            2 => {
                if repeated {
                    return true;
                }
                let direction = match key {
                    0x26 | 0x57 => game::Direction::Up,
                    0x28 | 0x53 => game::Direction::Down,
                    0x25 | 0x41 => game::Direction::Left,
                    0x27 | 0x44 => game::Direction::Right,
                    _ => return false,
                };
                self.game.snake_turn(direction);
            }
            5 => match key {
                0x57 => {
                    if !repeated {
                        self.game.up(true);
                    }
                }
                0x26 => {
                    if !repeated {
                        self.game.up(false);
                    }
                }
                0x53 | 0x28 => self.game.down(),
                _ => return false,
            },
            _ => return false,
        }
        self.invalidate(false);
        true
    }
    fn key(&mut self, key: u32) {
        if self.net_edit.is_some() {
            if key == 0x1b {
                self.net_edit = None;
            } else if unsafe { GetKeyState(0x11) } < 0 {
                if key == 0x41 {
                    if let Some((_, s)) = &mut self.net_edit {
                        s.clear();
                    }
                }
                if key == 0x56 {
                    if let Some(value) = clipboard_get() {
                        if let Some((_, s)) = &mut self.net_edit {
                            *s = value
                                .trim()
                                .chars()
                                .filter(|c| {
                                    c.is_ascii_digit() || *c == '.' || *c == ':' || *c == '#'
                                })
                                .take(24)
                                .collect();
                        }
                    }
                }
            }
            self.invalidate(true);
            return;
        }
        if self.color_edit.is_some() {
            if key == 0x1b {
                self.color_edit = None;
            } else if key == 0x41 && unsafe { GetKeyState(0x11) } < 0 {
                if let Some((_, text)) = &mut self.color_edit {
                    text.clear();
                }
            } else if key == 0x56 && unsafe { GetKeyState(0x11) } < 0 {
                if let Some(value) = clipboard_get() {
                    let value = value.trim();
                    let hex = value.strip_prefix('#').unwrap_or(value);
                    if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                        if let Some((_, text)) = &mut self.color_edit {
                            *text = format!("#{:06}", hex.to_ascii_uppercase());
                        }
                    }
                }
            }
            self.invalidate(true);
            return;
        }
        if let Some(i) = self.capture {
            if key == 0x1b {
                self.capture = None;
                self.register();
            } else if !keys::modifier(key) {
                let b = Binding {
                    mods: keys::modifiers(),
                    key,
                };
                if let Some(c) = &mut self.draft {
                    let mut proposed = c.clone();
                    proposed.bindings[i] = Some(b);
                    proposed.binding_enabled[i] = true;
                    if keys::unique(&proposed.active_bindings()) {
                        c.bindings = proposed.bindings;
                        c.binding_enabled = proposed.binding_enabled;
                    } else {
                        self.status = Status::Conflict;
                    }
                }
                self.capture = None;
                self.register();
            }
            self.invalidate(true);
        } else if key == 0x1b {
            if self.popup.take().is_some() {
                self.cue(sound::Cue::Click);
                self.invalidate(true);
            } else if self.page != Page::Main {
                self.action(Action::Cancel);
            }
        }
    }
    fn show(&mut self) {
        self.close_tray_popup();
        unsafe {
            self.visible = true;
            ShowWindow(self.hwnd, 5);
            SetForegroundWindow(self.hwnd);
            self.invalidate(true);
        }
    }
    fn hide(&mut self) {
        unsafe {
            if !self.tray_ok {
                return;
            }
            self.visible = false;
            ShowWindow(self.hwnd, 0);
            if self.save_at.is_some() {
                self.save();
            }
        }
    }
    fn quit(&mut self) {
        unsafe {
            if self.closing {
                return;
            }
            self.closing = true;
            self.close_tray_popup();
            self.save();
            self.stop();
            if let Some(e) = self.other_engine.take() {
                e.stop();
            }
            keys::unregister(self.hwnd);
            if self.tray_ok {
                tray(self.hwnd, self.icon, false);
                self.tray_ok = false;
            }
            DestroyWindow(self.hwnd);
        }
    }
}
fn xy(l: isize) -> (i32, i32) {
    ((l as u16 as i16) as i32, ((l >> 16) as u16 as i16) as i32)
}
unsafe extern "system" fn wndproc(h: H, m: u32, w: usize, l: isize) -> isize {
    if !APP.is_null() {
        let a = &mut *APP;
        if h == a.hwnd {
            if m == a.taskbar && a.taskbar != 0 {
                a.tray_ok = tray(h, a.icon, true);
                return 0;
            }
            match m {
                0x000f => {
                    a.paint();
                    return 0;
                }
                0x0083 => return 0,
                0x0085 => return 0,
                0x0086 => {
                    let result = DefWindowProcW(h, m, w, l);
                    native::suppress_dwm_border(h);
                    return result;
                }
                0x0006 => {
                    let result = DefWindowProcW(h, m, w, l);
                    native::suppress_dwm_border(h);
                    return result;
                }
                0x0084 => {
                    let (sx, sy) = xy(l);
                    let mut point = Point { x: sx, y: sy };
                    ScreenToClient(h, &mut point);
                    let mut client = R::default();
                    GetClientRect(h, &mut client);
                    let edge = 7;
                    if point.x < edge
                        || point.x >= client.r - edge
                        || point.y < edge
                        || point.y >= client.b - edge
                    {
                        return 1;
                    }
                    let (_, logical_y) = a.graphics.coords(point.x, point.y);
                    if (8..73).contains(&logical_y) && a.hit(point.x, point.y).is_none() {
                        return 2;
                    }
                    return 1;
                }
                0x0014 => return 1,
                0x0005 => {
                    a.invalidate(a.layout_anim.is_none());
                    return 0;
                }
                0x0201 | 0x0203 => {
                    let (x, y) = xy(l);
                    a.down(x, y, m == 0x0203);
                    return 0;
                }
                0x0202 => {
                    let (x, y) = xy(l);
                    a.up(x, y);
                    return 0;
                }
                0x0204 => {
                    let (x, y) = xy(l);
                    if let Some(Action::Select(i)) = a.hit(x, y) {
                        a.toggle_channel(i);
                    } else if a.hit(x, y) == Some(Action::Lcd) {
                        a.action(Action::LcdBack);
                    }
                    return 0;
                }
                0x0205 | 0x0206 => return 0,
                0x0200 => {
                    let (x, y) = xy(l);
                    a.motion(x, y);
                    return 0;
                }
                0x02a3 => {
                    a.hover = None;
                    a.tracking_mouse = false;
                    a.invalidate(true);
                    return 0;
                }
                0x0215 => {
                    a.window_resize = None;
                    a.dial_drag = None;
                    a.sound_drag = false;
                    return 0;
                }
                0x020a => {
                    let (x, y) = xy(l);
                    let mut pt = Point { x, y };
                    ScreenToClient(h, &mut pt);
                    a.wheel(pt.x, pt.y, ((w >> 16) as u16 as i16) as i32);
                    return 0;
                }
                0x0100 | 0x0104 if a.capture.is_some() => {
                    a.key(w as u32);
                    return 0;
                }
                0x0102 if a.color_edit.is_some() || a.net_edit.is_some() => {
                    a.character(w as u32);
                    return 0;
                }
                0x0100 if a.color_edit.is_some() || a.net_edit.is_some() => {
                    if w == 0x1b || ((w == 0x41 || w == 0x56) && GetKeyState(0x11) < 0) {
                        a.key(w as u32);
                        return 0;
                    }
                }
                0x0100 if w == 0x1b => {
                    a.key(w as u32);
                    return 0;
                }
                0x0100 if a.game_key(w as u32, l & (1 << 30) != 0) => return 0,
                0x0312 => {
                    a.hotkey(w);
                    return 0;
                }
                0x0113 => {
                    a.tick();
                    return 0;
                }
                0x8003 => {
                    a.quit();
                    return 0;
                }
                0x8001 => {
                    match l as u32 {
                        0x0203 => a.show(),
                        0x0205 => a.tray_menu(),
                        _ => {}
                    }
                    return 0;
                }
                0x0010 => {
                    a.close_request();
                    return 0;
                }
                0x0011 => return 1,
                0x0016 => {
                    if w != 0 {
                        a.quit();
                    }
                    return 0;
                }
                0x0002 => {
                    KillTimer(h, 1);
                    PostQuitMessage(0);
                    return 0;
                }
                _ => {}
            }
        }
    }
    DefWindowProcW(h, m, w, l)
}
fn main() {
    unsafe {
        SetProcessDPIAware();
        let cls = wide("RustMixPixelWindow");
        let existing = FindWindowW(cls.as_ptr(), null());
        let tray_start = std::env::args().any(|a| a == "--tray");
        if existing != 0 {
            if !tray_start {
                PostMessageW(existing, 0x8001, 0, 0x0203);
            }
            return;
        }
        let instance = GetModuleHandleW(null());
        let (cfg, ins, outs, loopbacks) = config::load();
        if cfg.autostart {
            let _ = native::autostart(true);
        }
        let icons = std::array::from_fn(native::icon);
        let icon = icons[cfg.icon_style.min(config::ICON_COUNT - 1)];
        let wc = WClass {
            style: 1 | 2 | 8,
            proc: Some(wndproc),
            cls_extra: 0,
            win_extra: 0,
            instance,
            icon,
            cursor: LoadCursorW(0, 32512usize as *const u16),
            brush: 0,
            menu: null(),
            name: cls.as_ptr(),
        };
        if RegisterClassW(&wc) == 0 {
            return;
        }
        if !tray_popup::register(instance) {
            for icon in icons {
                if icon != 0 {
                    DestroyIcon(icon);
                }
            }
            return;
        }
        let mut work = R {
            l: 0,
            t: 0,
            r: 1280,
            b: 900,
        };
        SystemParametersInfoW(0x30, 0, (&mut work as *mut R).cast(), 0);
        let scale = ((work.r - work.l - 50) as f32 / 1000.)
            .min((work.b - work.t - 65) as f32 / 860.)
            .min(1.15)
            .max(0.55);
        let style = 0x8003_0000;
        let r = R {
            l: 0,
            t: 0,
            r: (1000. * scale) as i32,
            b: (860. * scale) as i32,
        };
        let hwnd = CreateWindowExW(
            0,
            cls.as_ptr(),
            wide(concat!("RUSTMIX v", env!("CARGO_PKG_VERSION"))).as_ptr(),
            style,
            work.l + (work.r - work.l - r.r + r.l) / 2,
            work.t + (work.b - work.t - r.b + r.t) / 2,
            r.r - r.l,
            r.b - r.t,
            0,
            0,
            instance,
            null_mut(),
        );
        if hwnd == 0 {
            for icon in icons {
                if icon != 0 {
                    DestroyIcon(icon);
                }
            }
            return;
        }
        native::suppress_dwm_border(hwnd);
        let apps = Vec::new();
        let (audio_tx, audio_samples) = std::sync::mpsc::channel();
        std::thread::spawn(move || loop {
            let sessions = wasapi::playback_sessions();
            if audio_tx.send((Instant::now(), sessions)).is_err() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        });
        let shared = Arc::new(Shared::new());
        let other_shared = Arc::new(Shared::with_net(shared.net.clone()));
        let mut app = Box::new(App {
            sounds: sound::Player::new(),
            sound_drag: false,
            hwnd,
            icon,
            icons,
            taskbar: RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()),
            tray_ok: false,
            tray_popup: 0,
            tray_scale: 1.,
            tray_vbn: false,
            tray_hover: None,
            tray_pressed: None,
            tray_wheel: 0,
            closing: false,
            visible: false,
            remembered: cfg.outputs,
            other_remembered: cfg.vbn_mixer.outputs,
            cfg,
            draft: None,
            ins,
            outs,
            loopbacks,
            apps,
            audio_seen: std::collections::HashMap::new(),
            audio_scan_at: Instant::now(),
            audio_samples,
            selected: 0,
            net_out_selected: 0,
            net_focus_out: false,
            page: Page::Main,
            popup: None,
            scroll: 0,
            capture: None,
            color_edit: None,
            vbn: false,
            btr: false,
            btr_receiver: btr::Receiver::new(),
            btr_scroll: 0,
            narrow_rect: None,
            layout_anim: None,
            fader_anim: None,
            dial_drag: None,
            dial_target_out: false,
            dial_anim: None,
            volume_frame: false,
            mixer_anim: None,
            mixer_frame: false,
            last_tick: Instant::now(),
            last_lcd_frame: 0,
            lcd_mode: 0,
            game: game::Game::default(),
            lcd_lines: Vec::new(),
            started_at: Instant::now(),
            net_service: None,
            peers: Vec::new(),
            net_edit: None,
            peer_poll: Instant::now(),
            last_net_stats: Default::default(),
            update_indicator: false,
            pressed: None,
            hover: None,
            tracking_mouse: false,
            drag: None,
            window_resize: None,
            graphics: Graphics::new(),
            hits: Vec::new(),
            base_hits: Vec::new(),
            meters: Vec::new(),
            dirty: true,
            shared,
            other_shared,
            engine: None,
            other_engine: None,
            other_selected: 0,
            status: Status::Ready,
            detail: String::new(),
            save_at: None,
            peaks: [0.; 8],
            master_peak: 0.,
            registered: false,
            wheel: 0,
        });
        APP = &mut *app;
        let initial_icon_style = app.cfg.icon_style;
        app.graphics.set_app_icon(native::icon(initial_icon_style));
        native::set_window_icon(hwnd, icon);
        app.sync();
        app.register();
        updater::check_in_background();
        app.tray_ok = tray(hwnd, icon, true);
        SetTimer(hwnd, 1, 16, 0);
        if tray_start && app.tray_ok {
            app.start();
        } else {
            app.show();
        }
        let mut msg: Msg = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        APP = null_mut();
        drop(app);
        for icon in icons {
            if icon != 0 {
                DestroyIcon(icon);
            }
        }
    }
}
