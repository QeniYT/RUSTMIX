use crate::audio::{Params, SourceKind};
use crate::{
    config::{Config, LANGUAGES},
    i18n::{icon_label, text, T},
    native::{palette, BoxR as B, Graphics},
};
#[path = "wide.rs"]
mod wide;
pub use wide::{draw_lcd, draw_volume, render_wide};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Param {
    Volume,
    Gate,
    Bass,
    Mid,
    Treble,
    Threshold,
    Ratio,
    Makeup,
    Master,
}
impl Param {
    pub fn range(self) -> (f32, f32, f32, f32) {
        match self {
            Self::Volume => (0., 200., 1., 100.),
            Self::Master => (0., 200., 1., 100.),
            Self::Gate => (-70., -5., 0.5, -40.),
            Self::Bass | Self::Mid | Self::Treble => (-15., 15., 0.5, 0.),
            Self::Threshold => (-60., 0., 0.5, -24.),
            Self::Ratio => (1., 20., 0.1, 4.),
            Self::Makeup => (0., 24., 0.5, 0.),
        }
    }
    pub fn value(self, p: Params, master: f32) -> f32 {
        match self {
            Self::Volume => p.volume,
            Self::Gate => p.threshold,
            Self::Bass => p.bass,
            Self::Mid => p.mid,
            Self::Treble => p.treble,
            Self::Threshold => p.comp_threshold,
            Self::Ratio => p.ratio,
            Self::Makeup => p.makeup,
            Self::Master => master,
        }
    }
    pub fn set(self, p: &mut Params, master: &mut f32, v: f32) {
        let (lo, hi, step, _) = self.range();
        let v = if matches!(self, Self::Volume) {
            v
        } else {
            ((v - lo) / step).round() * step + lo
        };
        let v = v.clamp(lo, hi);
        match self {
            Self::Volume => p.volume = v,
            Self::Gate => p.threshold = v,
            Self::Bass => p.bass = v,
            Self::Mid => p.mid = v,
            Self::Treble => p.treble = v,
            Self::Threshold => p.comp_threshold = v,
            Self::Ratio => p.ratio = v,
            Self::Makeup => p.makeup = v,
            Self::Master => *master = v,
        }
    }
    pub fn display(self, v: f32) -> String {
        match self {
            Self::Volume if v > 0. && v < 10. => format!("{v:.1}%"),
            Self::Volume | Self::Master => format!("{v:.0}%"),
            Self::Ratio => format!("{v:.1}:1"),
            _ => format!("{v:+.1} dB"),
        }
    }
}
pub fn volume_position(percent: f32) -> f32 {
    (percent / 200.).clamp(0., 1.)
}
pub fn volume_at(position: f32) -> f32 {
    position.clamp(0., 1.) * 200.
}
pub const MASTER_FADER_CENTER: f32 = 545.5;
pub const MASTER_FADER_TRAVEL: f32 = 280.;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Main,
    General,
    Hotkeys,
    Theme,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pop {
    Input,
    Loopback,
    Output(usize),
    Language,
    Driver,
    Buffer,
    Rate,
    Applications,
    NetPeer(usize),
    NetTarget(usize),
    NetSource(usize),
    NetSearch(usize),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Select(usize),
    DialSelect(usize),
    NetOutSelect(usize),
    Popup(Pop),
    Choose(usize),
    ScrollPopup(i32),
    Settings,
    Page(Page),
    Vbn(bool),
    Btr(bool),
    BtrRefresh,
    BtrPair,
    BtrSoundSettings,
    BtrToggle(usize),
    BtrScroll(i32),
    ReturnMixer,
    VbnDial,
    VbnOutputDial,
    VbnInputFader,
    VbnOutputFader,
    Lcd,
    LcdBack,
    ResetSection(u8),
    NetService,
    NetEdit(usize),
    NetInput(usize),
    NetSend(usize),
    NetSearch(usize),
    Enable,
    Mute,
    Gate,
    Eq,
    Comp,
    Knob(Param),
    OutputOn(usize),
    Run,
    MasterMute,
    Theme(usize),
    Icon(usize),
    Autostart,
    TrayClose,
    SoundToggle,
    SoundVolume,
    SoundTest,
    Cable(usize),
    Bind(usize),
    ToggleBind(usize),
    ClearBind(usize),
    Save,
    Cancel,
    Reset,
    SourceMode,
    Color(usize),
    CopyTheme,
    PasteTheme,
    ImportTheme,
    ExportTheme,
    EditColor(usize),
    Update,
    Support(usize),
    Minimize,
    Close,
}
#[derive(Clone, Copy)]
pub struct Hit {
    pub r: B,
    pub action: Action,
}
#[derive(Clone, Copy)]
pub enum Source {
    Input(usize),
    Master,
}
#[derive(Clone, Copy)]
pub struct Meter {
    pub r: B,
    pub source: Source,
    pub vertical: bool,
}
#[derive(Clone, Copy)]
pub struct View<'a> {
    pub cfg: &'a Config,
    pub settings: Option<&'a Config>,
    pub ins: &'a [(i32, String)],
    pub outs: &'a [(i32, String)],
    pub loopbacks: &'a [(i32, String)],
    pub apps: &'a [crate::native::AppProcess],
    pub selected: usize,
    pub net_out_selected: usize,
    pub net_focus_out: bool,
    pub page: Page,
    pub vbn: bool,
    pub btr: bool,
    pub btr_devices: &'a [crate::btr::Device],
    pub btr_message: &'a str,
    pub btr_scroll: usize,
    pub fader_volume: f32,
    pub send_volume: f32,
    pub dial_position: f32,
    pub net_dial_position: f32,
    pub mixer_visual: Option<crate::motion::Visual>,
    pub lcd_mode: u8,
    pub game: crate::game::Snapshot,
    pub lcd_lines: &'a [String],
    pub peers: &'a [crate::net::Peer],
    pub net_running: bool,
    pub net_stats: crate::net::Stats,
    pub net_edit: Option<(usize, &'a str)>,
    pub popup: Option<Pop>,
    pub popup_scroll: usize,
    pub capture: Option<usize>,
    pub color_edit: Option<(usize, &'a str)>,
    pub pressed: Option<Action>,
    pub hover: Option<Action>,
    pub running: bool,
    pub status: &'a str,
    pub icons: [crate::native::H; crate::config::ICON_COUNT],
}
impl View<'_> {
    fn lang(&self) -> usize {
        self.settings().language
    }
    fn t(&self, k: T) -> &'static str {
        text(self.lang(), k)
    }
    fn settings(&self) -> &Config {
        self.settings.unwrap_or(self.cfg)
    }
    fn device(&self, id: i32, input: bool) -> String {
        if id == -2 {
            return self.t(T::Off).to_uppercase();
        }
        if id == -1 {
            return self.t(T::DefaultDevice).to_uppercase();
        }
        (if input { self.ins } else { self.outs })
            .iter()
            .find(|x| x.0 == id)
            .map(|x| x.1.clone())
            .unwrap_or_else(|| self.t(T::NoDevice).into())
    }
    fn source_name(&self) -> String {
        let r = &self.cfg.routes[self.selected];
        match r.source {
            SourceKind::Device => self.device(r.device, true),
            SourceKind::Network => "RUSTVBN".into(),
            SourceKind::Loopback => self
                .loopbacks
                .iter()
                .find(|x| x.0 == r.loopback)
                .map(|x| format!("{} · {}", self.t(T::SourceLoopback).to_uppercase(), x.1))
                .unwrap_or_else(|| self.t(T::SourceLoopback).to_uppercase()),
            SourceKind::Application => self
                .apps
                .iter()
                .find(|a| a.pid == r.process_id)
                .map(|a| {
                    format!(
                        "{} · {} · PID {}",
                        self.t(T::SourceApplication),
                        a.name,
                        a.pid
                    )
                })
                .unwrap_or_else(|| r.process_name.clone()),
        }
    }
    fn value(&self, p: Param) -> f32 {
        p.value(self.visual().params, self.cfg.master)
    }
    fn visual(&self) -> crate::motion::Visual {
        self.mixer_visual.unwrap_or_else(|| {
            crate::motion::Visual::from_params(self.cfg.routes[self.selected].params)
        })
    }
}
fn fit(g: &mut Graphics, s: &str, width: i32, mut size: i32, bold: bool) -> i32 {
    while size > 9 && g.text_width_style(s, size, bold) > width {
        size -= 1;
    }
    size
}
fn label(g: &mut Graphics, v: &View, r: B, k: T, size: i32, bold: bool, center: bool) {
    let s = v.t(k).to_uppercase();
    let size = fit(g, &s, r.w - 4, size, bold);
    g.text(r, &s, size, bold, center, g.pal.text);
}
fn button(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, r: B, s: &str, a: Action, active: bool) {
    let down = v.pressed == Some(a);
    let hover = v.hover == Some(a);
    if matches!(a, Action::Mute | Action::MasterMute | Action::Close) {
        g.red_surface(r, down || active);
    } else {
        g.button_surface(r, active, down);
    }
    if hover && !active && !down {
        g.fill(B::new(r.x + 7, r.y + 4, r.w - 14, 2), g.pal.accent);
    }
    if active && matches!(a, Action::Mute | Action::MasterMute) {
        g.fill(B::new(r.x + 6, r.y + r.h - 5, r.w - 12, 2), g.pal.red);
    }
    if active && matches!(a, Action::Enable | Action::Run) {
        g.fill(B::new(r.x + 6, r.y + r.h - 5, r.w - 12, 2), g.pal.green);
    }
    let s = s.to_uppercase();
    let size = fit(g, &s, r.w - 18, 15, true);
    g.text(
        B::new(r.x + 7, r.y + if down { 2 } else { 0 }, r.w - 14, r.h),
        &s,
        size,
        true,
        true,
        if active || down {
            g.pal.accent
        } else {
            g.pal.text
        },
    );
    h.push(Hit { r, action: a });
}
fn update_button(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, r: B) {
    if !crate::updater::has_update() {
        return;
    }
    let action = Action::Update;
    let down = v.pressed == Some(action);
    let green = crate::native::rgb(54, 211, 133);
    g.button_surface(r, false, down);
    g.fill(B::new(r.x + 3, r.y + 3, r.w - 6, r.h - 6), green);
    g.fill(
        B::new(r.x + 5, r.y + 5, r.w - 10, r.h - 10),
        crate::native::blend(g.pal.well, green, 0.13),
    );
    g.text(
        B::new(r.x + 3, r.y + 2, r.w - 6, r.h - 4),
        "↻",
        24,
        true,
        true,
        green,
    );
    h.push(Hit { r, action });
}
fn support_button(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, r: B, index: usize) {
    let action = Action::Support(index);
    let down = v.pressed == Some(action);
    let hover = v.hover == Some(action);
    g.button_surface(r, false, down);
    if hover && !down {
        g.fill(B::new(r.x + 5, r.y + 4, r.w - 10, 2), g.pal.accent);
    }
    let dx = if down { 1 } else { 0 };
    let cx = r.x + r.w / 2 + dx;
    let cy = r.y + r.h / 2 + dx;
    match index {
        0 => {
            let orange = crate::native::rgb(255, 113, 48);
            let highlight = crate::native::rgb(255, 154, 91);
            g.fill(B::new(cx - 7, cy - 10, 3, 20), orange);
            g.circle(cx + 2, cy + 1, 8, orange);
            g.circle(cx + 2, cy + 1, 4, g.pal.well);
            g.fill(B::new(cx - 4, cy - 8, 2, 4), highlight);
            g.fill(B::new(cx - 3, cy - 6, 2, 4), highlight);
        }
        1 => {
            let cup = g.pal.text;
            let red = crate::native::rgb(242, 82, 91);
            g.circle(cx + 8, cy + 1, 5, cup);
            g.circle(cx + 8, cy + 1, 2, g.pal.well);
            g.polygon(
                &[
                    (cx - 8, cy - 5),
                    (cx + 4, cy - 5),
                    (cx + 4, cy + 4),
                    (cx + 2, cy + 7),
                    (cx - 6, cy + 7),
                    (cx - 8, cy + 4),
                ],
                cup,
            );
            g.fill(
                B::new(cx - 9, cy - 6, 14, 2),
                crate::native::rgb(174, 218, 241),
            );
            g.circle(cx - 2, cy - 1, 2, red);
            g.circle(cx + 1, cy - 1, 2, red);
            g.polygon(&[(cx - 4, cy), (cx + 3, cy), (cx, cy + 4)], red);
            g.fill(B::new(cx - 5, cy - 10, 1, 3), g.pal.dim);
            g.fill(B::new(cx - 1, cy - 12, 1, 4), g.pal.dim);
        }
        _ => {
            let mark = g.pal.text;
            g.polygon(
                &[
                    (cx - 7, cy - 3),
                    (cx - 8, cy - 11),
                    (cx - 1, cy - 8),
                    (cx, cy - 4),
                ],
                mark,
            );
            g.polygon(
                &[
                    (cx, cy - 4),
                    (cx + 1, cy - 8),
                    (cx + 8, cy - 11),
                    (cx + 7, cy - 3),
                ],
                mark,
            );
            g.circle(cx, cy, 8, mark);
            g.polygon(
                &[
                    (cx - 6, cy + 3),
                    (cx + 6, cy + 3),
                    (cx + 9, cy + 8),
                    (cx + 6, cy + 10),
                    (cx - 6, cy + 10),
                    (cx - 9, cy + 8),
                ],
                mark,
            );
            g.fill(B::new(cx - 3, cy - 1, 2, 2), g.pal.well);
            g.fill(B::new(cx + 2, cy - 1, 2, 2), g.pal.well);
            g.fill(B::new(cx - 1, cy + 2, 2, 1), g.pal.well);
        }
    }
    h.push(Hit { r, action });
}
fn channel_button(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, r: B, s: &str, i: usize) {
    let action = Action::Select(i);
    let params = v.cfg.routes[i].params;
    let down = v.pressed == Some(action);
    let working = params.enabled && !params.mute;
    g.channel_surface(r, working || down);
    if v.hover == Some(action) && !working && !down {
        g.fill(B::new(r.x + 7, r.y + 4, r.w - 14, 2), g.pal.accent);
    }
    let s = s.to_uppercase();
    let size = fit(g, &s, r.w - 18, 15, true);
    let color = if v.selected == i || down {
        g.pal.accent
    } else if working {
        g.pal.text
    } else {
        g.pal.dim
    };
    g.text(
        B::new(
            r.x + 7,
            r.y + if working || down { 2 } else { 0 },
            r.w - 14,
            r.h,
        ),
        &s,
        size,
        true,
        true,
        color,
    );
    h.push(Hit { r, action });
}
fn check_button(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, r: B, s: &str, a: Action, on: bool) {
    g.button_surface(r, on, v.pressed == Some(a));
    g.well(B::new(r.x + 10, r.y + 9, 21, r.h - 18));
    if on {
        g.checkmark(r.x + 13, r.y + r.h / 2 - 7);
    }
    let s = s.to_uppercase();
    let size = fit(g, &s, r.w - 48, 15, true);
    g.text(
        B::new(r.x + 40, r.y, r.w - 48, r.h),
        &s,
        size,
        true,
        false,
        g.pal.text,
    );
    h.push(Hit { r, action: a });
}
pub fn sound_track(wide: bool) -> B {
    if wide {
        B::new(130, 550, 171, 30)
    } else {
        B::new(128, 608, 172, 28)
    }
}
fn sound_toggle_button(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, r: B, enabled: bool) {
    let action = Action::SoundToggle;
    let down = v.pressed == Some(action);
    let hover = v.hover == Some(action);
    g.button_surface(r, enabled, down);
    if hover && !enabled && !down {
        g.fill(B::new(r.x + 5, r.y + 4, r.w - 10, 2), g.pal.accent);
    }
    let color = if enabled { g.pal.accent } else { g.pal.dim };
    let cx = r.x + 8;
    let cy = r.y + r.h / 2;
    g.fill(B::new(cx, cy - 4, 5, 8), color);
    for (x, y, w, height) in [
        (cx + 5, cy - 6, 2, 2),
        (cx + 7, cy - 4, 2, 2),
        (cx + 9, cy - 2, 2, 4),
        (cx + 7, cy + 2, 2, 2),
        (cx + 5, cy + 4, 2, 2),
    ] {
        g.fill(B::new(x, y, w, height), color);
    }
    let text = crate::i18n::sound_short_label(v.lang()).to_uppercase();
    let size = fit(g, &text, r.w - 31, 12, true);
    g.text(
        B::new(r.x + 22, r.y, r.w - 25, r.h),
        &text,
        size,
        true,
        true,
        if enabled { g.pal.accent } else { g.pal.text },
    );
    h.push(Hit { r, action });
}
fn sound_settings(g: &mut Graphics, v: &View, h: &mut Vec<Hit>) {
    let c = v.settings().ui_sound;
    let wide = v.vbn;
    let (toggle, test, volume, value) = if wide {
        (
            B::new(44, 550, 78, 30),
            B::new(371, 550, 113, 30),
            sound_track(true),
            B::new(309, 550, 54, 30),
        )
    } else {
        (
            B::new(40, 608, 80, 28),
            B::new(372, 608, 112, 28),
            sound_track(false),
            B::new(307, 608, 57, 28),
        )
    };
    sound_toggle_button(g, v, h, toggle, c.enabled);
    let cy = volume.y + volume.h / 2;
    let track_x = volume.x + 5;
    let track_w = volume.w - 10;
    g.fill(B::new(track_x, cy - 4, track_w, 8), g.pal.edge);
    g.fill(B::new(track_x + 1, cy - 3, track_w - 2, 6), g.pal.well);
    let pos = track_x + ((track_w - 1) as f32 * c.volume as f32 / 100.).round() as i32;
    if pos > track_x + 1 {
        g.fill(
            B::new(track_x + 1, cy - 2, pos - track_x - 1, 4),
            g.pal.accent,
        );
    }
    g.circle(pos, cy, 9, g.pal.edge);
    g.circle(pos, cy - 1, 7, g.pal.hi);
    g.circle(pos, cy, 5, g.pal.accent);
    g.circle(pos, cy, 2, g.pal.panel);
    g.well(value);
    g.text(value, &format!("{}%", c.volume), 13, true, true, g.pal.text);
    h.push(Hit {
        r: volume,
        action: Action::SoundVolume,
    });
    button(
        g,
        v,
        h,
        test,
        crate::i18n::test_sound_label(v.lang()),
        Action::SoundTest,
        false,
    );
}
fn switch(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, r: B, on: bool, a: Action, level: f32) {
    g.well(r);
    let p = g.pal;
    let level = level.clamp(0., 1.);
    let pos = r.x + 4 + ((r.w - 18) as f32 * level).round() as i32;
    g.fill(
        B::new(pos, r.y + 5, 10, r.h - 10),
        crate::native::blend(p.hi, p.green, level),
    );
    let s = v.t(if on { T::On } else { T::SwitchOff }).to_uppercase();
    let size = fit(g, &s, r.w - 30, 11, true);
    g.text(
        B::new(r.x + 15, r.y, r.w - 30, r.h),
        &s,
        size,
        true,
        true,
        crate::native::blend(p.dim, p.green, level),
    );
    h.push(Hit { r, action: a });
}
fn plaque(g: &mut Graphics, v: &View, r: B, k: T) {
    if g.pal.text & 255 < 80 {
        g.panel(r, false);
    } else {
        g.well(r);
    }
    for x in [r.x + 7, r.x + r.w - 8] {
        g.circle(x, r.y + r.h / 2, 2, g.pal.dim);
    }
    let s = v.t(k).to_uppercase();
    let size = fit(g, &s, r.w - 24, 13, true);
    g.text(
        B::new(r.x + 12, r.y, r.w - 24, r.h),
        &s,
        size,
        true,
        true,
        g.pal.text,
    );
}
fn panel(g: &mut Graphics, r: B) {
    g.panel(r, false);
    for (x, y) in [
        (r.x + 10, r.y + 10),
        (r.x + r.w - 10, r.y + 10),
        (r.x + 10, r.y + r.h - 10),
        (r.x + r.w - 10, r.y + r.h - 10),
    ] {
        g.screw(x, y);
    }
}
fn dial(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, x: i32, y: i32, p: Param, k: T) {
    let value = v.value(p);
    let (lo, hi, _, _) = p.range();
    plaque(g, v, B::new(x - 132, y - 12, 92, 24), k);
    g.knob(x, y, 19, value, lo, hi);
    g.text(
        B::new(x - 48, y + 23, 96, 19),
        &p.display(value),
        14,
        true,
        true,
        g.pal.accent,
    );
    h.push(Hit {
        r: B::new(x - 29, y - 26, 58, 69),
        action: Action::Knob(p),
    });
}
fn color_hex(c: u32) -> String {
    format!(
        "#{:02X}{:02X}{:02X}",
        c & 255,
        (c >> 8) & 255,
        (c >> 16) & 255
    )
}
fn source_button(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, r: B) {
    let active = v.pressed == Some(Action::SourceMode);
    g.button_surface(r, false, active);
    let source = v.cfg.routes[v.selected].source;
    let p = g.pal;
    match source {
        SourceKind::Device => {
            g.fill(B::new(r.x + 14, r.y + 7, 8, 15), p.accent);
            g.fill(B::new(r.x + 12, r.y + 20, 12, 3), p.accent);
            g.fill(B::new(r.x + 17, r.y + 23, 3, 5), p.accent);
        }
        SourceKind::Loopback => {
            g.text(
                B::new(r.x + 3, r.y + 2, r.w - 6, r.h - 4),
                "↻",
                25,
                true,
                true,
                p.accent,
            );
        }
        SourceKind::Application => {
            for (dx, dy) in [(9, 9), (19, 9), (9, 19), (19, 19)] {
                g.fill(B::new(r.x + dx, r.y + dy, 7, 7), p.accent);
            }
        }
        SourceKind::Network => {
            g.text(r, "≋", 23, true, true, p.accent);
        }
    }
    h.push(Hit {
        r,
        action: Action::SourceMode,
    });
}
fn brush_button(g: &mut Graphics, v: &View, r: B) {
    let active = v.page == Page::Theme;
    g.button_surface(r, active, v.pressed == Some(Action::Page(Page::Theme)));
    let color = g.pal.text;
    for i in 0..13 {
        g.fill(B::new(r.x + 13 + i, r.y + 22 - i, 3, 3), color);
    }
    for i in 0..4 {
        g.fill(B::new(r.x + 10 + i, r.y + 23 + i, 4, 2), color);
    }
}
fn driver_name(v: &View, index: usize) -> String {
    match index {
        0 => format!("WASAPI · {}", v.t(T::Shared)),
        1 => format!("WASAPI · {}", v.t(T::Exclusive)),
        _ => "WinMM".into(),
    }
}
pub fn choices(v: &View, p: Pop) -> Vec<(i32, String)> {
    match p {
        Pop::Input => {
            let mut list = Vec::new();
            list.push((-2, v.t(T::Off).to_uppercase()));
            list.extend(v.ins.iter().map(|(i, _)| (*i, v.device(*i, true))));
            list
        }
        Pop::Loopback => v.loopbacks.iter().map(|(i, n)| (*i, n.clone())).collect(),
        Pop::Applications => v
            .apps
            .iter()
            .map(|a| (a.pid as i32, a.name.clone()))
            .collect(),
        Pop::NetPeer(_) => {
            let mut list = vec![(-2, v.t(T::Off).into()), (-1000, v.device(-1, true))];
            for (n, (id, _)) in v.ins.iter().enumerate() {
                list.push((-1001 - n as i32, v.device(*id, true)));
            }
            for (p, peer) in v.peers.iter().enumerate() {
                for stream in 0..4 {
                    list.push((
                        (p * 4 + stream) as i32,
                        format!("{} · {} {}", peer.name, v.t(T::Channel), stream + 1),
                    ));
                }
            }
            list
        }
        Pop::NetTarget(_) | Pop::NetSearch(_) => {
            let mut list = vec![(-2, v.t(T::Off).into())];
            list.extend(
                v.peers
                    .iter()
                    .enumerate()
                    .map(|(i, p)| (i as i32, format!("{} · {}", p.name, p.addr))),
            );
            if v.peers.is_empty() {
                list.push((
                    -9999,
                    if v.lang() == 0 {
                        "Участники пока не найдены".into()
                    } else {
                        "No peers found yet".into()
                    },
                ));
            }
            list
        }
        Pop::NetSource(_) => (0..4)
            .map(|i| (i, format!("{} {}", v.t(T::Channel), i + 1)))
            .collect(),
        Pop::Output(_) => std::iter::once((-2, v.t(T::Off).to_uppercase()))
            .chain(v.outs.iter().map(|(i, _)| (*i, v.device(*i, false))))
            .collect(),
        Pop::Language => LANGUAGES
            .iter()
            .enumerate()
            .map(|(i, s)| (i as i32, (*s).into()))
            .collect(),
        Pop::Driver => (0..3).map(|i| (i as i32, driver_name(v, i))).collect(),
        Pop::Buffer => [0, 4, 8, 16, 24, 40, 64, 100, 200]
            .iter()
            .map(|n| (*n, format!("{n} ms")))
            .collect(),
        Pop::Rate => [44100, 48000, 88200, 96000]
            .iter()
            .map(|n| (*n, format!("{n} Hz")))
            .collect(),
    }
}
fn selector(g: &mut Graphics, _v: &View, h: &mut Vec<Hit>, r: B, s: &str, p: Pop) {
    g.well(r);
    g.text(
        B::new(r.x + 9, r.y, r.w - 33, r.h),
        s,
        14,
        false,
        false,
        g.pal.text,
    );
    g.text(
        B::new(r.x + r.w - 26, r.y, 20, r.h),
        "▼",
        12,
        true,
        true,
        g.pal.dim,
    );
    h.push(Hit {
        r,
        action: Action::Popup(p),
    });
}
fn anchor(p: Pop) -> B {
    match p {
        Pop::Input | Pop::Loopback | Pop::Applications => B::new(200, 258, 410, 36),
        Pop::Output(i) => B::new(
            36 + (i % 2) as i32 * 238,
            694 + (i / 2) as i32 * 45,
            225,
            28,
        ),
        Pop::Language => B::new(230, 420, 264, 34),
        Pop::Driver => B::new(230, 494, 264, 34),
        Pop::Buffer => B::new(230, 536, 264, 34),
        Pop::Rate => B::new(690, 494, 253, 34),
        Pop::NetPeer(i) => B::new(388, 232 + i as i32 * 110, 340, 29),
        Pop::NetTarget(i) => B::new(936, 232 + i as i32 * 110, 300, 29),
        Pop::NetSource(i) => B::new(936, 267 + i as i32 * 110, 220, 24),
        Pop::NetSearch(_) => B::new(914, 224, 235, 28),
    }
}
pub fn popup_capacity(_p: Pop) -> usize {
    8
}
pub fn draw_mixer_controls(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, meters: &mut Vec<Meter>) {
    let p = g.pal;
    panel(g, B::new(12, 240, 976, 406));
    label(g, v, B::new(32, 258, 120, 36), T::Device, 15, true, false);
    let source_popup = match v.cfg.routes[v.selected].source {
        SourceKind::Device => Pop::Input,
        SourceKind::Loopback => Pop::Loopback,
        SourceKind::Application => Pop::Applications,
        SourceKind::Network => Pop::Input,
    };
    source_button(g, v, h, B::new(156, 258, 36, 36));
    selector(g, v, h, anchor(Pop::Input), &v.source_name(), source_popup);
    let q = v.cfg.routes[v.selected].params;
    let visual = v.visual();
    button(
        g,
        v,
        h,
        B::new(628, 258, 164, 36),
        v.t(if q.enabled { T::Active } else { T::Off }),
        Action::Enable,
        q.enabled,
    );
    button(
        g,
        v,
        h,
        B::new(808, 258, 160, 36),
        v.t(T::Mute),
        Action::Mute,
        q.mute,
    );
    g.fill(B::new(32, 303, 936, 1), p.edge);
    // The meter and the fader share the same top and bottom travel limits.
    g.well(B::new(34, 349, 74, 229));
    meters.push(Meter {
        r: B::new(39, 356, 64, 215),
        source: Source::Input(v.selected),
        vertical: true,
    });
    g.well(B::new(175, 349, 24, 229));
    for db in [12, 6, 0, -12, -24, -36, -48, -60] {
        let y = 360 + ((12 - db) as f32 / 72. * 207.).round() as i32;
        let s = if db > 0 {
            format!("+{db}")
        } else {
            db.to_string()
        };
        g.text(B::new(112, y - 8, 31, 16), &s, 10, true, true, p.dim);
        g.fill(B::new(148, y, 19, 1), p.dim);
        g.fill(B::new(205, y, 15, 1), p.dim);
    }
    let fy = 349 + ((1. - volume_position(visual.params.volume)) * 207.).round() as i32;
    g.fill(B::new(183, fy + 11, 8, 567 - (fy + 11)), p.accent);
    g.fader_cap(B::new(164, fy, 47, 22), true);
    h.push(Hit {
        r: B::new(137, 339, 100, 246),
        action: Action::Knob(Param::Volume),
    });
    g.well(B::new(155, 590, 65, 26));
    g.text(
        B::new(156, 590, 63, 26),
        &Param::Volume.display(visual.params.volume),
        13,
        true,
        true,
        p.accent,
    );
    g.fill(B::new(247, 318, 1, 306), p.edge);
    for y in [315, 417, 519] {
        panel(g, B::new(262, y, 706, 105));
    }
    for (n, (y, key, action, on)) in [
        (315, T::Gate, Action::Gate, q.gate),
        (417, T::Eq, Action::Eq, q.eq),
        (519, T::Comp, Action::Comp, q.comp),
    ]
    .into_iter()
    .enumerate()
    {
        label(g, v, B::new(282, y + 10, 140, 27), key, 16, true, false);
        switch(
            g,
            v,
            h,
            B::new(282, y + 46, 66, 26),
            on,
            action,
            visual.switches[n],
        );
    }
    dial(g, v, h, 676, 360, Param::Gate, T::Threshold);
    g.button_surface(
        B::new(794, 337, 150, 52),
        false,
        v.pressed == Some(Action::Vbn(true)),
    );
    g.app_badge(820, 363, 36);
    g.text(
        B::new(841, 338, 94, 50),
        "RUSTVBN",
        16,
        true,
        true,
        p.accent,
    );
    h.push(Hit {
        r: B::new(794, 337, 150, 52),
        action: Action::Vbn(true),
    });
    for (y, params) in [
        (
            462,
            [
                (Param::Bass, T::Bass),
                (Param::Mid, T::Mid),
                (Param::Treble, T::Treble),
            ],
        ),
        (
            564,
            [
                (Param::Threshold, T::Threshold),
                (Param::Ratio, T::Ratio),
                (Param::Makeup, T::Makeup),
            ],
        ),
    ] {
        for (x, (param, key)) in [544, 724, 904].into_iter().zip(params) {
            dial(g, v, h, x, y, param, key);
        }
    }
}

pub fn render(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, meters: &mut Vec<Meter>) {
    if v.vbn {
        render_wide(g, v, h, meters);
        draw_popup(g, v, h);
        return;
    }
    h.clear();
    meters.clear();
    g.lang = v.lang();
    g.pal = v
        .settings()
        .custom_palette
        .map(crate::native::Palette::from_colors)
        .unwrap_or_else(|| palette(v.settings().theme));
    let p = g.pal;
    g.raw_fill(p.bg);
    g.panel(B::new(8, 8, 984, 65), false);
    g.text(
        B::new(27, 10, 245, 58),
        "RUSTMIX",
        29,
        true,
        false,
        p.accent,
    );
    let version = format!("v{}", env!("CARGO_PKG_VERSION"));
    let brand_width = g.text_width("RUSTMIX", 29);
    g.text(
        B::new(27 + brand_width + 12, 34, 76, 25),
        &version,
        14,
        true,
        false,
        p.accent,
    );
    update_button(g, v, h, B::new(568, 20, 32, 39));
    button(
        g,
        v,
        h,
        B::new(606, 20, 150, 39),
        v.t(T::Settings),
        Action::Settings,
        v.page != Page::Main,
    );
    for (index, x) in [(0, 762), (1, 800), (2, 838)] {
        support_button(g, v, h, B::new(x, 20, 32, 39), index);
    }
    button(
        g,
        v,
        h,
        B::new(878, 20, 40, 39),
        "—",
        Action::Minimize,
        false,
    );
    button(g, v, h, B::new(926, 20, 40, 39), "×", Action::Close, false);
    g.gear(
        628,
        39,
        if v.page != Page::Main {
            p.accent
        } else {
            p.text
        },
    );
    panel(g, B::new(12, 82, 976, 148));
    label(g, v, B::new(32, 96, 936, 32), T::Inputs, 17, true, true);
    for i in 0..8 {
        let r = B::new(
            32 + (i % 4) as i32 * 237,
            137 + (i / 4) as i32 * 47,
            226,
            36,
        );
        let exists = i < v.cfg.routes.len();
        let s = format!("{} {}", v.t(T::Channel).to_uppercase(), i + 1);
        if exists {
            channel_button(g, v, h, r, &s, i);
        } else {
            g.panel(r, false);
            g.text(r, &s, 15, true, true, p.dim);
            h.push(Hit {
                r,
                action: Action::Select(i),
            });
        }
    }
    if v.page == Page::Main {
        if v.btr {
            draw_btr(g, v, h);
        } else {
            draw_mixer_controls(g, v, h, meters);
        }
    } else {
        panel(g, B::new(12, 240, 976, 406));
        let title = v.t(T::Settings).to_uppercase();
        let tw = g.text_width(&title, 17) + 10;
        let left = (1000 - tw - 30) / 2;
        g.gear(left + 10, 260, p.text);
        g.text(
            B::new(left + 26, 246, tw, 28),
            &title,
            17,
            true,
            false,
            p.text,
        );
        for (x, page, k) in [
            (278, Page::General, T::General),
            (532, Page::Hotkeys, T::Hotkeys),
        ] {
            button(
                g,
                v,
                h,
                B::new(x, 283, 190, 36),
                v.t(k),
                Action::Page(page),
                v.page == page,
            );
        }
        brush_button(g, v, B::new(478, 283, 44, 36));
        h.push(Hit {
            r: B::new(478, 283, 44, 36),
            action: Action::Page(Page::Theme),
        });
        let c = v.settings();
        match v.page {
            Page::General => {
                check_button(
                    g,
                    v,
                    h,
                    B::new(40, 331, 454, 36),
                    v.t(T::Autostart),
                    Action::Autostart,
                    c.autostart,
                );
                check_button(
                    g,
                    v,
                    h,
                    B::new(506, 331, 454, 36),
                    v.t(T::TrayClose),
                    Action::TrayClose,
                    c.close_to_tray,
                );
                label(g, v, B::new(40, 420, 176, 34), T::Language, 15, true, false);
                selector(
                    g,
                    v,
                    h,
                    anchor(Pop::Language),
                    LANGUAGES[c.language],
                    Pop::Language,
                );
                let icon_text = icon_label(c.language).to_uppercase();
                let icon_text_size = fit(g, &icon_text, 88, 14, true);
                g.text(
                    B::new(516, 420, 94, 34),
                    &icon_text,
                    icon_text_size,
                    true,
                    false,
                    g.pal.text,
                );
                for i in 0..crate::config::ICON_COUNT {
                    let r = B::new(690 + (253 - 34) * i as i32 / 4, 420, 34, 34);
                    let selected = c.icon_style == i;
                    if v.pressed == Some(Action::Icon(i)) {
                        g.fill(B::new(r.x, r.y + 2, r.w, r.h - 2), g.pal.well);
                    }
                    g.icon(
                        v.icons[i],
                        B::new(r.x, r.y + if selected { 2 } else { 0 }, r.w, r.h - 2),
                    );
                    if selected {
                        g.fill(B::new(r.x, r.y + r.h - 2, r.w, 2), g.pal.accent);
                    }
                    h.push(Hit {
                        r,
                        action: Action::Icon(i),
                    });
                }
                label(g, v, B::new(40, 376, 176, 36), T::Theme, 15, true, false);
                for (i, k) in [T::Dark, T::Cyan, T::Olive, T::Light]
                    .into_iter()
                    .enumerate()
                {
                    let r = B::new(230 + i as i32 * 184, 376, 178, 36);
                    button(g, v, h, r, v.t(k), Action::Theme(i), c.theme == i);
                    g.fill(B::new(r.x + 7, r.y + 5, 8, 8), palette(i).accent);
                }
                label(g, v, B::new(40, 465, 92, 24), T::Audio, 14, true, false);
                g.fill(B::new(138, 477, 805, 1), p.edge);
                label(g, v, B::new(40, 494, 176, 34), T::Driver, 14, true, false);
                selector(
                    g,
                    v,
                    h,
                    anchor(Pop::Driver),
                    &driver_name(v, c.audio.driver as usize),
                    Pop::Driver,
                );
                label(g, v, B::new(516, 494, 160, 34), T::Rate, 14, true, false);
                selector(
                    g,
                    v,
                    h,
                    anchor(Pop::Rate),
                    &format!("{} Hz", c.audio.rate),
                    Pop::Rate,
                );
                label(g, v, B::new(40, 536, 176, 34), T::Buffer, 14, true, false);
                selector(
                    g,
                    v,
                    h,
                    anchor(Pop::Buffer),
                    &format!("{} ms", c.audio.buffer_ms),
                    Pop::Buffer,
                );
                g.text(
                    B::new(516, 536, 160, 34),
                    &crate::i18n::cable_label(v.lang()).to_uppercase(),
                    14,
                    true,
                    false,
                    p.text,
                );
                for i in 0..3 {
                    let r = B::new(690 + i as i32 * 86, 536, 81, 34);
                    let name = format!("{} {}", crate::i18n::cable_label(v.lang()), i + 1);
                    button(g, v, h, r, &name, Action::Cable(i), c.cables[i]);
                }
                let cable_status = format!(
                    "{} · {} · {}",
                    crate::i18n::cable_label(v.lang()),
                    v.t(T::Driver),
                    v.t(T::Unavailable)
                );
                let status_size = fit(g, &cable_status, 423, 12, false);
                g.text(
                    B::new(516, 574, 427, 24),
                    &cable_status,
                    status_size,
                    false,
                    false,
                    p.dim,
                );
                sound_settings(g, v, h);
            }
            Page::Theme => {
                g.fill(B::new(32, 326, 936, 1), p.edge);
                label(
                    g,
                    v,
                    B::new(34, 332, 430, 26),
                    T::ThemeEditor,
                    16,
                    true,
                    true,
                );
                let colors = c
                    .custom_palette
                    .unwrap_or_else(|| palette(c.theme).colors());
                let labels = [
                    T::ColorBackground,
                    T::ColorPanel,
                    T::ColorBorder,
                    T::ColorHighlight,
                    T::ColorWell,
                    T::ColorText,
                    T::ColorDim,
                    T::ColorAccent,
                    T::ColorGreen,
                    T::ColorRed,
                ];
                for (i, (key, color)) in labels.into_iter().zip(colors).enumerate() {
                    let y = 360 + i as i32 * 24;
                    label(g, v, B::new(38, y, 184, 22), key, 12, true, false);
                    g.well(B::new(222, y, 134, 22));
                    let value = v
                        .color_edit
                        .filter(|(index, _)| *index == i)
                        .map(|(_, text)| text.to_owned())
                        .unwrap_or_else(|| color_hex(color));
                    let value = if v.color_edit.is_some_and(|(index, _)| index == i) {
                        format!("{value}_")
                    } else {
                        value
                    };
                    g.text(B::new(230, y, 118, 22), &value, 13, true, false, p.text);
                    g.well(B::new(366, y, 43, 22));
                    g.fill(B::new(371, y + 5, 33, 12), color);
                    h.push(Hit {
                        r: B::new(366, y, 43, 22),
                        action: Action::Color(i),
                    });
                    h.push(Hit {
                        r: B::new(222, y, 134, 22),
                        action: Action::EditColor(i),
                    });
                }
                g.fill(B::new(486, 335, 1, 257), p.edge);
                label(
                    g,
                    v,
                    B::new(505, 332, 455, 26),
                    T::ThemeCode,
                    16,
                    true,
                    true,
                );
                panel(g, B::new(505, 360, 455, 230));
                label(
                    g,
                    v,
                    B::new(520, 368, 425, 22),
                    T::ThemeCode,
                    13,
                    true,
                    false,
                );
                g.text(
                    B::new(520, 393, 425, 38),
                    &format!("{} · 10", v.t(T::CodeReady)),
                    12,
                    false,
                    false,
                    p.dim,
                );
                let code = crate::config::encode_palette(&colors);
                g.well(B::new(520, 434, 425, 40));
                let parts: Vec<_> = code.split('-').collect();
                let first = format!("{}-{}", parts[0], parts[1..=5].join("-"));
                let second = parts[6..].join("-");
                g.text(B::new(528, 435, 410, 19), &first, 11, true, false, p.text);
                g.text(B::new(528, 453, 410, 19), &second, 11, true, false, p.text);
                button(
                    g,
                    v,
                    h,
                    B::new(520, 480, 205, 30),
                    v.t(T::CopyCode),
                    Action::CopyTheme,
                    false,
                );
                button(
                    g,
                    v,
                    h,
                    B::new(736, 480, 209, 30),
                    v.t(T::PasteCode),
                    Action::PasteTheme,
                    false,
                );
                button(
                    g,
                    v,
                    h,
                    B::new(520, 516, 205, 30),
                    v.t(T::ImportFile),
                    Action::ImportTheme,
                    false,
                );
                button(
                    g,
                    v,
                    h,
                    B::new(736, 516, 209, 30),
                    v.t(T::ExportFile),
                    Action::ExportTheme,
                    false,
                );
                g.text(
                    B::new(522, 550, 418, 32),
                    v.t(T::CodeReady),
                    11,
                    true,
                    false,
                    p.green,
                );
            }
            Page::Hotkeys => {
                for i in 0..9 {
                    let x = if i == 8 {
                        40
                    } else {
                        40 + (i / 4) as i32 * 463
                    };
                    let y = if i == 8 {
                        555
                    } else {
                        328 + (i % 4) as i32 * 49
                    };
                    if i == 8 {
                        g.fill(B::new(40, 542, 903, 1), p.dim);
                    }
                    let name = if i == 8 {
                        v.t(T::MuteAll).into()
                    } else {
                        format!("{} {}", v.t(T::Channel), i + 1)
                    };
                    let on = c.binding_enabled[i] && c.bindings[i].is_some();
                    let check = B::new(x, y + 4, 25, 27);
                    g.well(check);
                    if on {
                        g.checkmark(x + 6, y + 9);
                    }
                    h.push(Hit {
                        r: B::new(x, y, 124, 35),
                        action: Action::ToggleBind(i),
                    });
                    let name_w = if i == 8 { 216 } else { 94 };
                    g.text(
                        B::new(x + 31, y, name_w, 35),
                        &name.to_uppercase(),
                        13,
                        true,
                        false,
                        p.text,
                    );
                    let bx = x + if i == 8 { 251 } else { 127 };
                    let s = if v.capture == Some(i) {
                        v.t(T::PressKey).into()
                    } else {
                        crate::keys::describe(c.bindings[i], v.lang())
                    };
                    button(
                        g,
                        v,
                        h,
                        B::new(bx, y, 218, 35),
                        &s,
                        Action::Bind(i),
                        v.capture == Some(i),
                    );
                    button(
                        g,
                        v,
                        h,
                        B::new(bx + 226, y, 94, 35),
                        v.t(T::Clear),
                        Action::ClearBind(i),
                        false,
                    );
                }
            }
            Page::Main => {}
        }
        for (r, key, action, active) in [
            (
                B::new(588, 605, 116, 31),
                if v.page == Page::Theme {
                    T::ThemeReset
                } else {
                    T::Reset
                },
                Action::Reset,
                false,
            ),
            (B::new(710, 605, 120, 31), T::Cancel, Action::Cancel, false),
            (B::new(836, 605, 128, 31), T::Save, Action::Save, false),
        ] {
            button(g, v, h, r, v.t(key), action, active);
        }
    }
    if v.btr && v.page == Page::Main {
        draw_btr_output(g, v, h);
    } else {
        panel(g, B::new(12, 655, 976, 135));
        label(g, v, B::new(12, 660, 506, 20), T::Outputs, 15, true, true);
        for i in 0..4 {
            let x = 36 + (i % 2) as i32 * 238;
            let y = 694 + (i / 2) as i32 * 45;
            selector(
                g,
                v,
                h,
                B::new(x, y, 191, 28),
                &format!(
                    "{} · {}",
                    ["1–6", "1–6", "7", "8"][i],
                    v.device(v.cfg.outputs[i], false)
                ),
                Pop::Output(i),
            );
            button(
                g,
                v,
                h,
                B::new(x + 193, y, 32, 28),
                if v.cfg.outputs[i] == -2 { "+" } else { "−" },
                Action::OutputOn(i),
                v.cfg.outputs[i] != -2,
            );
        }
        g.fill(B::new(518, 686, 1, 91), p.edge);
        label(g, v, B::new(528, 660, 440, 20), T::Master, 15, true, true);
        let val = v.cfg.master;
        g.well(B::new(538, 701, 290, 15));
        let w = (val / 200. * MASTER_FADER_TRAVEL).round() as i32;
        g.fill(B::new(543, 706, w, 5), p.accent);
        g.fader_cap(B::new(533 + w, 692, 25, 33), false);
        h.push(Hit {
            r: B::new(534, 690, 300, 37),
            action: Action::Knob(Param::Master),
        });
        g.well(B::new(835, 694, 120, 28));
        g.text(
            B::new(836, 694, 118, 28),
            &Param::Master.display(val),
            13,
            true,
            true,
            p.accent,
        );
        meters.push(Meter {
            r: B::new(536, 739, 422, 28),
            source: Source::Master,
            vertical: false,
        });
    }
    if v.btr || v.page != Page::Main {
        g.text(
            B::new(20, 800, 695, 38),
            &v.status.to_uppercase(),
            12,
            true,
            false,
            p.dim,
        );
        let r = B::new(810, 800, 174, 38);
        g.button_surface(r, false, v.pressed == Some(Action::ReturnMixer));
        g.text(r, "RUSTMIX", 14, true, true, p.text);
        h.push(Hit {
            r,
            action: Action::ReturnMixer,
        });
    } else {
        button(
            g,
            v,
            h,
            B::new(16, 800, 178, 38),
            v.t(if v.running { T::Stop } else { T::Start }),
            Action::Run,
            v.running,
        );
        button(
            g,
            v,
            h,
            B::new(201, 800, 178, 38),
            v.t(T::MuteAll),
            Action::MasterMute,
            v.cfg.master_mute,
        );
        g.text(
            B::new(390, 800, 300, 38),
            &v.status.to_uppercase(),
            13,
            true,
            false,
            p.dim,
        );
        button(
            g,
            v,
            h,
            B::new(700, 800, 132, 38),
            "RUSTVBN",
            Action::Vbn(true),
            false,
        );
        button(
            g,
            v,
            h,
            B::new(840, 800, 144, 38),
            "BTR",
            Action::Btr(true),
            false,
        );
    }
    draw_popup(g, v, h);
}

fn btr_draw_copy(g: &mut Graphics, v: &View) {
    let requirement = if v.lang() == 0 {
        "Требуется Windows 10 версии 2004 или новее."
    } else {
        "Requires Windows 10 version 2004 or later."
    };
    let limitation = if v.lang() == 0 {
        "Принимается медиазвук; звонки и микрофон зависят от Hands-Free в Windows."
    } else {
        "Media audio only; call and microphone routing depends on Windows Hands-Free."
    };
    g.text(
        B::new(32, 568, 900, 20),
        requirement,
        11,
        false,
        false,
        g.pal.dim,
    );
    g.text(
        B::new(32, 588, 900, 20),
        limitation,
        11,
        false,
        false,
        g.pal.dim,
    );
}

fn btr_scan_label(v: &View) -> &'static str {
    if v.lang() == 0 {
        "ПОИСК"
    } else {
        "SCAN"
    }
}

fn btr_pair_label(v: &View) -> &'static str {
    if v.lang() == 0 {
        "СОПРЯЖЕНИЕ"
    } else {
        "PAIR"
    }
}

fn btr_sound_label(v: &View) -> &'static str {
    if v.lang() == 0 {
        "НАСТРОЙКИ ЗВУКА"
    } else {
        "SOUND SETTINGS"
    }
}

fn btr_connection_label(v: &View, connected: bool) -> &'static str {
    match (v.lang() == 0, connected) {
        (true, true) => "ОТКЛЮЧИТЬ",
        (true, false) => "ПОДКЛЮЧИТЬ",
        (false, true) => "DISCONNECT",
        (false, false) => "CONNECT",
    }
}

fn draw_btr(g: &mut Graphics, v: &View, h: &mut Vec<Hit>) {
    let p = g.pal;
    let r = B::new(12, 240, 976, 406);
    panel(g, r);
    g.text(
        B::new(30, 252, 700, 30),
        "BTR · BLUETOOTH AUDIO RECEIVER",
        17,
        true,
        false,
        p.text,
    );
    let connected = v
        .btr_devices
        .iter()
        .filter(|device| device.connected)
        .count();
    let connected_label = if v.lang() == 0 {
        format!("ПОДКЛЮЧЕНО {connected}/2")
    } else {
        format!("CONNECTED {connected}/2")
    };
    g.text(
        B::new(602, 250, 158, 34),
        &connected_label,
        11,
        true,
        true,
        p.green,
    );
    button(
        g,
        v,
        h,
        B::new(766, 250, 104, 34),
        btr_pair_label(v),
        Action::BtrPair,
        false,
    );
    button(
        g,
        v,
        h,
        B::new(882, 250, 88, 34),
        btr_scan_label(v),
        Action::BtrRefresh,
        false,
    );
    if v.btr_devices.is_empty() {
        let msg = if v.lang() == 0 {
            "Bluetooth-приёмники не найдены."
        } else {
            "No Bluetooth receivers found."
        };
        g.text(B::new(34, 304, 920, 60), msg, 15, false, false, p.dim);
    } else {
        let end = (v.btr_scroll + 4).min(v.btr_devices.len());
        for (row, index) in (v.btr_scroll..end).enumerate() {
            let device = &v.btr_devices[index];
            let y = 294 + row as i32 * 61;
            panel(g, B::new(28, y, 944, 53));
            g.text(
                B::new(42, y + 3, 560, 45),
                &device.name,
                14,
                true,
                false,
                p.text,
            );
            let state = if device.connected {
                if v.lang() == 0 {
                    "ПОДКЛЮЧЕНО"
                } else {
                    "CONNECTED"
                }
            } else if v.lang() == 0 {
                "СОПРЯЖЕНО"
            } else {
                "PAIRED"
            };
            g.text(
                B::new(603, y + 3, 170, 45),
                state,
                12,
                true,
                true,
                if device.connected { p.green } else { p.dim },
            );
            button(
                g,
                v,
                h,
                B::new(795, y + 8, 160, 36),
                btr_connection_label(v, device.connected),
                Action::BtrToggle(index),
                device.connected,
            );
        }
        if v.btr_devices.len() > 4 {
            button(
                g,
                v,
                h,
                B::new(860, 552, 42, 30),
                "↑",
                Action::BtrScroll(-1),
                false,
            );
            button(
                g,
                v,
                h,
                B::new(908, 552, 42, 30),
                "↓",
                Action::BtrScroll(1),
                false,
            );
        }
    }
    btr_draw_copy(g, v);
    g.text(
        B::new(32, 612, 900, 24),
        &v.btr_message,
        11,
        false,
        false,
        p.dim,
    );
}

fn draw_btr_output(g: &mut Graphics, v: &View, h: &mut Vec<Hit>) {
    panel(g, B::new(12, 655, 976, 135));
    label(g, v, B::new(12, 660, 976, 22), T::Outputs, 15, true, true);
    g.well(B::new(32, 692, 686, 70));
    g.text(
        B::new(48, 696, 654, 62),
        &format!("{} · {}", v.t(T::Output), v.t(T::DefaultDevice)),
        15,
        true,
        true,
        g.pal.accent,
    );
    button(
        g,
        v,
        h,
        B::new(734, 708, 234, 40),
        btr_sound_label(v),
        Action::BtrSoundSettings,
        false,
    );
}
pub fn draw_popup(g: &mut Graphics, v: &View, h: &mut Vec<Hit>) {
    let p = g.pal;
    if let Some(pop) = v.popup {
        let a = h
            .iter()
            .rev()
            .find(|hit| {
                hit.action == Action::Popup(pop)
                    || matches!((pop,hit.action),(Pop::NetSearch(i),Action::NetSearch(j)) if i==j)
            })
            .map(|hit| hit.r)
            .unwrap_or_else(|| anchor(pop));
        h.clear();
        let items = choices(v, pop);
        let capacity = popup_capacity(pop);
        let count = items.len().min(capacity).max(1);
        let y = if a.y + a.h + count as i32 * 30 > 790 {
            a.y - count as i32 * 30
        } else {
            a.y + a.h
        };
        let w = if matches!(
            pop,
            Pop::Input | Pop::Loopback | Pop::Applications | Pop::Output(_)
        ) {
            let longest = items
                .iter()
                .map(|(_, s)| g.text_width(s, 14))
                .max()
                .unwrap_or(0);
            (longest + 48).max(a.w).min(if v.vbn { 1464 } else { 964 })
        } else {
            a.w
        };
        let right = if v.vbn { 1484 } else { 984 };
        let x = a.x.min(right - w).max(16);
        let r = B::new(x, y, w, count as i32 * 30 + 6);
        g.panel(r, true);
        if items.is_empty() && pop == Pop::Applications {
            g.text(
                B::new(r.x + 10, r.y + 3, r.w - 20, 30),
                crate::i18n::no_audio_label(v.lang()),
                13,
                false,
                false,
                p.dim,
            );
        }
        for (j, (id, s)) in items.iter().skip(v.popup_scroll).take(count).enumerate() {
            let rr = B::new(
                r.x + 4,
                r.y + 3 + j as i32 * 30,
                r.w - if items.len() > capacity { 30 } else { 8 },
                30,
            );
            if *id == -9999 {
                g.fill(B::new(rr.x + 7, rr.y + 14, rr.w - 14, 1), p.edge);
                g.text(
                    B::new(rr.x + 10, rr.y, rr.w - 20, rr.h),
                    s,
                    10,
                    true,
                    true,
                    p.dim,
                );
            } else {
                let text_size = fit(g, s, rr.w - 12, 14, false);
                g.text(
                    B::new(rr.x + 6, rr.y, rr.w - 12, rr.h),
                    s,
                    text_size,
                    false,
                    false,
                    p.text,
                );
                h.push(Hit {
                    r: rr,
                    action: Action::Choose(j + v.popup_scroll),
                });
            }
        }
        if items.len() > capacity {
            let x = r.x + r.w - 24;
            button(
                g,
                v,
                h,
                B::new(x, r.y + 4, 20, 27),
                "▲",
                Action::ScrollPopup(-1),
                false,
            );
            button(
                g,
                v,
                h,
                B::new(x, r.y + r.h - 31, 20, 27),
                "▼",
                Action::ScrollPopup(1),
                false,
            );
            g.well(B::new(x + 6, r.y + 35, 8, r.h - 70));
            let travel = r.h - 84;
            let y = r.y + 37 + travel * v.popup_scroll as i32 / (items.len() - capacity) as i32;
            g.fill(B::new(x + 8, y, 4, 10), p.accent);
        }
    }
}
pub fn draw_meters(g: &mut Graphics, meters: &[Meter], peaks: [f32; 8], master: f32) {
    let p = g.pal;
    for m in meters {
        let value = match m.source {
            Source::Input(i) => peaks[i],
            Source::Master => master,
        };
        let level = if value > 0.00001 {
            ((20. * value.log10() + 60.) / 60.).clamp(0., 1.)
        } else {
            0.
        };
        g.fill(m.r, p.well);
        if !m.vertical && m.r.h < 8 {
            let width = ((m.r.w as f32) * level).round() as i32;
            if width > 0 {
                g.fill(
                    B::new(m.r.x, m.r.y, width, m.r.h),
                    if level > 0.9 { p.accent } else { p.green },
                );
            }
            continue;
        }
        let n = if m.vertical {
            30
        } else if m.r.h < 30 {
            12
        } else {
            40
        };
        for i in 0..n {
            let active = (i as f32 / n as f32) < level;
            let col = if !active {
                p.edge
            } else if i as f32 / n as f32 > 0.90 {
                p.red
            } else if i as f32 / n as f32 > 0.70 {
                p.accent
            } else {
                p.green
            };
            if m.vertical {
                let w = (m.r.w - 9) / 2;
                let step = (m.r.h - 8) as f32 / n as f32;
                let y = m.r.y + m.r.h - 4 - ((i + 1) as f32 * step) as i32;
                for x in [m.r.x + 3, m.r.x + 6 + w] {
                    g.fill(B::new(x, y, w, (step as i32 - 2).max(1)), col);
                }
            } else {
                let step = (m.r.w - 6) as f32 / n as f32;
                let x = m.r.x + 3 + (i as f32 * step) as i32;
                g.fill(
                    B::new(x, m.r.y + 4, (step as i32 - 1).max(1), m.r.h - 8),
                    col,
                );
            }
        }
    }
}

#[cfg(test)]
mod preview_tests {
    use super::*;
    #[test]
    #[ignore = "Writes visual previews to RUSTMIX_PREVIEW_DIR"]
    fn render_previews() {
        #[link(name = "user32")]
        extern "system" {
            fn GetDC(h: isize) -> isize;
            fn ReleaseDC(h: isize, dc: isize) -> i32;
        }
        let dir = std::path::PathBuf::from(std::env::var("RUSTMIX_PREVIEW_DIR").unwrap());
        std::fs::create_dir_all(&dir).unwrap();
        let dc = unsafe { GetDC(0) };
        let mut g = Graphics::new();
        g.resize(dc, 1000, 860);
        let mut cfg = Config::default();
        for _ in 0..5 {
            cfg.routes.push(crate::audio::Route {
                source: SourceKind::Device,
                device: -1,
                loopback: -1,
                process_id: 0,
                process_name: String::new(),
                params: Params::default(),
            });
        }
        cfg.routes[0].params.gate = true;
        cfg.routes[0].params.eq = true;
        cfg.routes[0].params.comp = true;
        cfg.outputs = [-1, 0, 1, -2];
        let ins = vec![(-1, "Windows default".into())];
        let outs = vec![
            (-1, "Windows default".into()),
            (0, "Virtual cable".into()),
            (1, "Headphones".into()),
        ];
        for theme in 0..4 {
            cfg.theme = theme;
            let view = View {
                cfg: &cfg,
                settings: None,
                ins: &ins,
                outs: &outs,
                loopbacks: &[],
                apps: &[],
                selected: 0,
                net_out_selected: 0,
                net_focus_out: false,
                game: crate::game::Snapshot::default(),
                page: Page::Main,
                popup: None,
                popup_scroll: 0,
                capture: None,
                color_edit: None,
                pressed: None,
                hover: None,
                running: true,
                status: "Микширование",
                icons: [0; crate::config::ICON_COUNT],
                vbn: false,
                fader_volume: 100.,
                send_volume: 100.,
                dial_position: 4.,
                mixer_visual: None,
                lcd_mode: 0,
                net_dial_position: 0.,
                lcd_lines: &[],
                peers: &[],
                net_running: false,
                net_stats: Default::default(),
                net_edit: None,
            };
            let mut hits = Vec::new();
            let mut meters = Vec::new();
            render(&mut g, &view, &mut hits, &mut meters);
            draw_meters(
                &mut g,
                &meters,
                [0.6, 0.2, 0.08, 0.4, 0.01, 0.3, 0., 0.],
                0.7,
            );
            g.snapshot(&dir.join(format!("theme-{theme}.bmp"))).unwrap();
            if theme == 0 {
                let view = View {
                    page: Page::General,
                    settings: Some(&cfg),
                    ..view
                };
                render(&mut g, &view, &mut hits, &mut meters);
                g.snapshot(&dir.join("settings.bmp")).unwrap();
                let hotkeys = View {
                    page: Page::Hotkeys,
                    ..view
                };
                render(&mut g, &hotkeys, &mut hits, &mut meters);
                g.snapshot(&dir.join("hotkeys.bmp")).unwrap();
            }
        }
        cfg.theme = 1;
        let mut vbn_cfg = cfg.clone();
        vbn_cfg.swap_mixer();
        vbn_cfg.routes[0].device = -1;
        vbn_cfg.routes[0].params.enabled = true;
        vbn_cfg.outputs = [-1, 0, 1, -2];
        vbn_cfg.net.incoming[1] = "192.168.1.20:49832#1".into();
        vbn_cfg.routes[1].source = SourceKind::Network;
        vbn_cfg.routes[1].params.enabled = true;
        vbn_cfg.net.targets[0] = "192.168.1.20:49832".into();
        vbn_cfg.net.send[0] = true;
        g.resize(dc, 1500, 860);
        g.layout(true, None);
        let wide_view = View {
            cfg: &vbn_cfg,
            settings: Some(&vbn_cfg),
            ins: &ins,
            outs: &outs,
            loopbacks: &[],
            apps: &[],
            selected: 0,
            net_out_selected: 0,
            net_focus_out: false,
            game: crate::game::Snapshot::default(),
            page: Page::General,
            vbn: true,
            fader_volume: 100.,
            send_volume: 100.,
            dial_position: 0.,
            net_dial_position: 0.,
            mixer_visual: None,
            lcd_mode: 0,
            lcd_lines: &[],
            peers: &[],
            net_running: true,
            net_stats: crate::net::Stats {
                incoming: [None, Some(48000), None, None],
                outgoing: [Some(48000), None, None, None],
            },
            net_edit: None,
            popup: None,
            popup_scroll: 0,
            capture: None,
            color_edit: None,
            pressed: None,
            hover: None,
            running: true,
            status: "Готово",
            icons: [0; crate::config::ICON_COUNT],
        };
        render(&mut g, &wide_view, &mut Vec::new(), &mut Vec::new());
        draw_lcd(&mut g, &wide_view, 3000);
        g.snapshot(&dir.join("wide-settings.bmp")).unwrap();
        let vbn_view = View {
            page: Page::Main,
            settings: None,
            ..wide_view
        };
        render(&mut g, &vbn_view, &mut Vec::new(), &mut Vec::new());
        draw_lcd(&mut g, &vbn_view, 3000);
        g.snapshot(&dir.join("wide-vbn.bmp")).unwrap();
        let filled_view = View {
            fader_volume: 165.,
            dial_position: 2.5,
            mixer_visual: None,
            ..vbn_view
        };
        render(&mut g, &filled_view, &mut Vec::new(), &mut Vec::new());
        draw_lcd(&mut g, &filled_view, 3000);
        g.snapshot(&dir.join("wide-filled.bmp")).unwrap();
        let mut light_cfg = vbn_cfg.clone();
        light_cfg.theme = 3;
        let light_settings = View {
            cfg: &light_cfg,
            settings: Some(&light_cfg),
            ..wide_view
        };
        render(&mut g, &light_settings, &mut Vec::new(), &mut Vec::new());
        draw_lcd(&mut g, &light_settings, 3000);
        g.snapshot(&dir.join("wide-light-settings.bmp")).unwrap();
        for mode in 1..=5 {
            let lcd_view = View {
                lcd_mode: mode,
                ..vbn_view
            };
            render(&mut g, &lcd_view, &mut Vec::new(), &mut Vec::new());
            draw_lcd(&mut g, &lcd_view, 3000);
            g.snapshot(&dir.join(format!("wide-lcd-{mode}.bmp")))
                .unwrap();
        }
        g.resize(dc, 1440, 900);
        g.layout(false, None);
        let long_outs = vec![
            (-1, "Windows default".into()),
            (
                0,
                "CABLE Input (VB-Audio Virtual Cable 16-channel audio device)".into(),
            ),
        ];
        let view = View {
            cfg: &cfg,
            settings: None,
            ins: &ins,
            outs: &long_outs,
            loopbacks: &[],
            apps: &[],
            selected: 0,
            net_out_selected: 0,
            net_focus_out: false,
            game: crate::game::Snapshot::default(),
            page: Page::Main,
            popup: Some(Pop::Output(0)),
            popup_scroll: 0,
            capture: None,
            color_edit: None,
            pressed: None,
            hover: None,
            running: false,
            status: "Готово",
            icons: [0; crate::config::ICON_COUNT],
            vbn: false,
            fader_volume: 100.,
            send_volume: 100.,
            dial_position: 4.,
            mixer_visual: None,
            lcd_mode: 0,
            net_dial_position: 0.,
            lcd_lines: &[],
            peers: &[],
            net_running: false,
            net_stats: Default::default(),
            net_edit: None,
        };
        render(&mut g, &view, &mut Vec::new(), &mut Vec::new());
        g.snapshot(&dir.join("wide-popup.bmp")).unwrap();
        g.resize(dc, 1000, 860);
        for theme in 0..4 {
            for language in 0..crate::config::LANGUAGES.len() {
                cfg.theme = theme;
                cfg.language = language;
                for page in [Page::Main, Page::General, Page::Hotkeys] {
                    let view = View {
                        cfg: &cfg,
                        settings: Some(&cfg),
                        ins: &ins,
                        outs: &long_outs,
                        loopbacks: &[],
                        apps: &[],
                        selected: 0,
                        net_out_selected: 0,
                        net_focus_out: false,
                        game: crate::game::Snapshot::default(),
                        page,
                        popup: None,
                        popup_scroll: 0,
                        capture: None,
                        color_edit: None,
                        pressed: None,
                        hover: None,
                        running: false,
                        status: "Ready",
                        icons: [0; crate::config::ICON_COUNT],
                        vbn: false,
                        fader_volume: 100.,
                        send_volume: 100.,
                        dial_position: 4.,
                        mixer_visual: None,
                        lcd_mode: 0,
                        net_dial_position: 0.,
                        lcd_lines: &[],
                        peers: &[],
                        net_running: false,
                        net_stats: Default::default(),
                        net_edit: None,
                    };
                    let mut hits = Vec::new();
                    render(&mut g, &view, &mut hits, &mut Vec::new());
                    for hit in &hits {
                        assert!(
                            hit.r.x >= 0
                                && hit.r.y >= 0
                                && hit.r.x + hit.r.w <= 1000
                                && hit.r.y + hit.r.h <= 860
                        );
                    }
                    if theme == 3 && language == 8 {
                        g.snapshot(&dir.join(format!("hindi-{page:?}.bmp")))
                            .unwrap();
                    }
                }
            }
        }
        unsafe {
            ReleaseDC(0, dc);
        }
    }
}
#[cfg(test)]
mod fader_tests {
    use super::*;
    #[test]
    fn fader_is_linear_and_reversible() {
        assert_eq!(volume_at(0.), 0.);
        assert_eq!(volume_at(0.5), 100.);
        assert_eq!(volume_at(1.), 200.);
        for percent in [0., 1., 25., 50., 100., 150., 200.] {
            let pos = volume_position(percent);
            assert!((pos - percent / 200.).abs() < 0.0001);
            assert!((volume_at(pos) - percent).abs() < 0.001);
        }
    }
}
