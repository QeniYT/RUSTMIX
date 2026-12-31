use crate::audio::{Options, Params, Route, SourceKind};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

pub const LANGUAGES: [&str; 31] = [
    "Русский",
    "English",
    "Español",
    "中文",
    "Português",
    "Deutsch",
    "日本語",
    "한국어",
    "हिन्दी",
    "Bahasa Indonesia",
    "Français",
    "Polski",
    "繁體中文",
    "Türkçe",
    "العربية",
    "ไทย",
    "Українська",
    "Italiano",
    "Čeština",
    "Tiếng Việt",
    "Nederlands",
    "Magyar",
    "Svenska",
    "Română",
    "Suomi",
    "Dansk",
    "Norsk",
    "Ελληνικά",
    "Български",
    "Slovenčina",
    "Беларуская",
];
pub const THEME_COUNT: usize = 4;
pub const ICON_COUNT: usize = 5;
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Binding {
    pub mods: u32,
    pub key: u32,
}
fn default_bindings() -> [Option<Binding>; 9] {
    std::array::from_fn(|i| {
        Some(if i < 8 {
            Binding {
                mods: 6,
                key: 0x31 + i as u32,
            }
        } else {
            Binding { mods: 7, key: 0x4d }
        })
    })
}
#[derive(Clone)]
pub struct Mixer {
    pub routes: Vec<Route>,
    pub outputs: [i32; 4],
    pub master: f32,
    pub master_mute: bool,
}
impl Default for Mixer {
    fn default() -> Self {
        Self {
            routes: (0..4)
                .map(|_| {
                    let mut params = Params::default();
                    params.enabled = false;
                    Route {
                        source: SourceKind::Device,
                        device: -2,
                        loopback: -2,
                        process_id: 0,
                        process_name: String::new(),
                        params,
                    }
                })
                .collect(),
            outputs: [-2; 4],
            master: 100.,
            master_mute: false,
        }
    }
}
#[derive(Clone)]
pub struct Config {
    pub ui_sound: crate::sound::Settings,
    pub vbn_mixer: Mixer,
    pub routes: Vec<Route>,
    pub outputs: [i32; 4],
    pub master: f32,
    pub master_mute: bool,
    pub audio: Options,
    pub cables: [bool; 3],
    pub language: usize,
    pub theme: usize,
    pub icon_style: usize,
    pub custom_palette: Option<[u32; 10]>,
    pub bindings: [Option<Binding>; 9],
    pub binding_enabled: [bool; 9],
    pub autostart: bool,
    pub close_to_tray: bool,
    pub net: crate::net::Settings,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            ui_sound: Default::default(),
            vbn_mixer: Mixer::default(),
            routes: vec![Route {
                source: SourceKind::Device,
                device: -1,
                loopback: -1,
                process_id: 0,
                process_name: String::new(),
                params: Params::default(),
            }],
            outputs: [-1, -2, -2, -2],
            master: 100.,
            master_mute: false,
            audio: Options::default(),
            cables: [false; 3],
            language: 0,
            theme: 0,
            icon_style: 0,
            custom_palette: None,
            bindings: default_bindings(),
            binding_enabled: [true; 9],
            autostart: false,
            close_to_tray: true,
            net: crate::net::Settings::default(),
        }
    }
}
impl Config {
    pub fn swap_mixer(&mut self) {
        std::mem::swap(&mut self.routes, &mut self.vbn_mixer.routes);
        std::mem::swap(&mut self.outputs, &mut self.vbn_mixer.outputs);
        std::mem::swap(&mut self.master, &mut self.vbn_mixer.master);
        std::mem::swap(&mut self.master_mute, &mut self.vbn_mixer.master_mute);
    }
    pub fn active_bindings(&self) -> [Option<Binding>; 9] {
        std::array::from_fn(|i| {
            if self.binding_enabled[i] {
                self.bindings[i]
            } else {
                None
            }
        })
    }
}
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct SavedRoute {
    source: SourceKind,
    device: String,
    loopback: String,
    process_name: String,
    process_id: u32,
    params: Params,
}
impl Default for SavedRoute {
    fn default() -> Self {
        Self {
            source: SourceKind::Device,
            device: "default".into(),
            loopback: "default".into(),
            process_name: String::new(),
            process_id: 0,
            params: Params::default(),
        }
    }
}
#[derive(Serialize, Deserialize)]
struct SavedMixer {
    routes: Vec<SavedRoute>,
    outputs: [String; 4],
    master: f32,
    master_mute: bool,
}
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    ui_sound: crate::sound::Settings,
    vbn_mixer: Option<SavedMixer>,
    version: u32,
    routes: Vec<SavedRoute>,
    outputs: [String; 4],
    master: f32,
    master_mute: bool,
    audio: Options,
    cables: [bool; 3],
    language: usize,
    theme: usize,
    icon_style: usize,
    custom_palette: Option<[u32; 10]>,
    bindings: [Option<Binding>; 9],
    binding_enabled: [bool; 9],
    autostart: bool,
    close_to_tray: bool,
    net: crate::net::Settings,
}
impl Default for Saved {
    fn default() -> Self {
        Self {
            ui_sound: Default::default(),
            version: 5,
            vbn_mixer: None,
            routes: vec![],
            outputs: ["default".into(), "off".into(), "off".into(), "off".into()],
            master: 100.,
            master_mute: false,
            audio: Options::default(),
            cables: [false; 3],
            language: 0,
            theme: 0,
            icon_style: 0,
            custom_palette: None,
            bindings: default_bindings(),
            binding_enabled: [true; 9],
            autostart: false,
            close_to_tray: true,
            net: crate::net::Settings::default(),
        }
    }
}
pub fn path() -> PathBuf {
    let exe_path = std::env::current_exe()
        .unwrap_or_else(|_| PathBuf::from("rustmix.exe"))
        .with_file_name("rustmix-config.json");
    if exe_path.exists() {
        return exe_path;
    }
    std::env::var_os("LOCALAPPDATA")
        .map(|p| PathBuf::from(p).join("RustMix").join("config.json"))
        .unwrap_or(exe_path)
}
fn name(id: i32, list: &[(i32, String)]) -> String {
    match id {
        -2 => "off".into(),
        -1 => "default".into(),
        _ => list
            .iter()
            .find(|x| x.0 == id)
            .map(|x| format!("device:{}", x.1))
            .unwrap_or_else(|| "off".into()),
    }
}
fn id(s: &str, list: &[(i32, String)]) -> i32 {
    match s {
        "default" => -1,
        "off" => -2,
        _ => s
            .strip_prefix("device:")
            .and_then(|n| list.iter().find(|x| x.1 == n).map(|x| x.0))
            .unwrap_or(-2),
    }
}
fn save_routes(
    routes: &[Route],
    ins: &[(i32, String)],
    loopbacks: &[(i32, String)],
) -> Vec<SavedRoute> {
    routes
        .iter()
        .map(|r| SavedRoute {
            source: r.source,
            device: name(r.device, ins),
            loopback: name(r.loopback, loopbacks),
            process_name: r.process_name.clone(),
            process_id: r.process_id,
            params: r.params,
        })
        .collect()
}
pub fn save(
    c: &Config,
    ins: &[(i32, String)],
    outs: &[(i32, String)],
    loopbacks: &[(i32, String)],
) -> Result<(), String> {
    let s = Saved {
        ui_sound: c.ui_sound,
        version: 5,
        vbn_mixer: Some(SavedMixer {
            routes: save_routes(&c.vbn_mixer.routes, ins, loopbacks),
            outputs: std::array::from_fn(|i| name(c.vbn_mixer.outputs[i], outs)),
            master: c.vbn_mixer.master,
            master_mute: c.vbn_mixer.master_mute,
        }),
        routes: save_routes(&c.routes, ins, loopbacks),
        outputs: std::array::from_fn(|i| name(c.outputs[i], outs)),
        master: c.master,
        master_mute: c.master_mute,
        audio: c.audio,
        cables: c.cables,
        language: c.language,
        theme: c.theme,
        icon_style: c.icon_style,
        custom_palette: c.custom_palette,
        bindings: c.bindings,
        binding_enabled: c.binding_enabled,
        autostart: c.autostart,
        close_to_tray: c.close_to_tray,
        net: c.net.clone(),
    };
    let json = serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?;
    let p = path();
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, json)
        .and_then(|_| std::fs::rename(&tmp, &p))
        .map_err(|e| e.to_string())
}
fn load_routes(
    routes: Vec<SavedRoute>,
    ins: &[(i32, String)],
    loopbacks: &[(i32, String)],
    apps: &[crate::native::AppProcess],
    limit: usize,
) -> Vec<Route> {
    routes
        .into_iter()
        .take(limit)
        .map(|r| {
            let mut p = r.params;
            let clamp =
                |x: f32, d: f32, a: f32, b: f32| if x.is_finite() { x.clamp(a, b) } else { d };
            p.volume = clamp(p.volume, 100., 0., 200.);
            p.threshold = clamp(p.threshold, -40., -70., -5.);
            p.bass = clamp(p.bass, 0., -15., 15.);
            p.mid = clamp(p.mid, 0., -15., 15.);
            p.treble = clamp(p.treble, 0., -15., 15.);
            p.comp_threshold = clamp(p.comp_threshold, -24., -60., 0.);
            p.ratio = clamp(p.ratio, 4., 1., 20.);
            p.makeup = clamp(p.makeup, 0., 0., 24.);
            Route {
                source: r.source,
                device: id(&r.device, ins),
                loopback: id(&r.loopback, loopbacks),
                process_id: apps
                    .iter()
                    .find(|a| a.pid == r.process_id && a.name.eq_ignore_ascii_case(&r.process_name))
                    .or_else(|| {
                        apps.iter()
                            .find(|a| a.name.eq_ignore_ascii_case(&r.process_name))
                    })
                    .map_or(0, |a| a.pid),
                process_name: r.process_name,
                params: p,
            }
        })
        .collect()
}
pub fn load() -> (
    Config,
    Vec<(i32, String)>,
    Vec<(i32, String)>,
    Vec<(i32, String)>,
) {
    let raw = std::fs::read_to_string(path())
        .ok()
        .and_then(|s| serde_json::from_str::<Saved>(&s).ok())
        .unwrap_or_default();
    let mut audio = raw.audio;
    if audio.driver > 2 {
        audio.driver = 0;
    }
    if ![44100, 48000, 88200, 96000].contains(&audio.rate) {
        audio.rate = 48000;
    }
    audio.buffer_ms = audio.buffer_ms.clamp(0, 200);
    let (ins, outs) = device_lists(audio.driver);
    let loopbacks = crate::wasapi::devices(false);
    let apps = crate::native::running_apps();
    let mut routes = load_routes(raw.routes, &ins, &loopbacks, &apps, 8);
    let mut vbn_mixer = Mixer::default();
    if let Some(saved) = raw.vbn_mixer {
        let loaded = load_routes(saved.routes, &ins, &loopbacks, &apps, 4);
        for (i, route) in loaded.into_iter().enumerate() {
            vbn_mixer.routes[i] = route;
        }
        vbn_mixer.outputs = std::array::from_fn(|i| id(&saved.outputs[i], &outs));
        vbn_mixer.master = if saved.master.is_finite() {
            saved.master.clamp(0., 200.)
        } else {
            100.
        };
        vbn_mixer.master_mute = saved.master_mute;
    } else {
        for (i, route) in routes.iter().skip(4).take(4).enumerate() {
            vbn_mixer.routes[i] = route.clone();
        }
        if routes.len() > 4 {
            vbn_mixer.outputs = std::array::from_fn(|i| id(&raw.outputs[i], &outs));
            vbn_mixer.master = if raw.master.is_finite() {
                raw.master.clamp(0., 200.)
            } else {
                100.
            };
        }
    }
    // Network sources belong to the separate network mixer.
    for route in &mut routes {
        if route.source == SourceKind::Network {
            route.source = SourceKind::Device;
            route.device = -2;
            route.params.enabled = false;
        }
    }
    if routes.is_empty() {
        routes = Config::default().routes;
    }
    let mut net = raw.net;
    if net.port == 0 || net.port == 49831 {
        net.port = crate::net::Settings::default().port;
    }
    let c = Config {
        ui_sound: crate::sound::Settings {
            enabled: raw.ui_sound.enabled,
            volume: raw.ui_sound.volume.min(100),
        },
        vbn_mixer,
        routes,
        outputs: std::array::from_fn(|i| id(&raw.outputs[i], &outs)),
        master: if raw.master.is_finite() {
            raw.master.clamp(0., 200.)
        } else {
            100.
        },
        master_mute: raw.master_mute,
        audio,
        cables: raw.cables,
        language: raw.language.min(LANGUAGES.len() - 1),
        theme: raw.theme.min(THEME_COUNT - 1),
        icon_style: raw.icon_style.min(ICON_COUNT - 1),
        custom_palette: raw
            .custom_palette
            .map(|colors| colors.map(|color| color & 0x00ff_ffff)),
        bindings: raw.bindings,
        binding_enabled: raw.binding_enabled,
        autostart: raw.autostart,
        close_to_tray: raw.close_to_tray,
        net,
    };
    (c, ins, outs, loopbacks)
}
pub fn device_lists(driver: u8) -> (Vec<(i32, String)>, Vec<(i32, String)>) {
    if driver == 2 {
        (crate::audio::devices(true), crate::audio::devices(false))
    } else {
        (crate::wasapi::devices(true), crate::wasapi::devices(false))
    }
}
pub fn remap(id: i32, old: &[(i32, String)], new: &[(i32, String)]) -> i32 {
    if id < 0 {
        return id;
    }
    old.iter()
        .find(|x| x.0 == id)
        .and_then(|x| new.iter().find(|y| y.1 == x.1))
        .map_or(-2, |x| x.0)
}

pub fn encode_palette(colors: &[u32; 10]) -> String {
    let parts: Vec<_> = colors
        .iter()
        .map(|&c| {
            format!(
                "{:02X}{:02X}{:02X}",
                c & 255,
                (c >> 8) & 255,
                (c >> 16) & 255
            )
        })
        .collect();
    format!("RM3-{}", parts.join("-"))
}
pub fn decode_palette(code: &str) -> Result<[u32; 10], String> {
    let mut parts = code.trim().split('-');
    if parts.next().map(|s| s.to_uppercase()).as_deref() != Some("RM3") {
        return Err("Код темы должен начинаться с RM3".into());
    }
    let mut out = [0u32; 10];
    for color in &mut out {
        let value = parts.next().ok_or("В коде темы должно быть 10 цветов")?;
        if value.len() != 6 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err("Каждый цвет должен содержать 6 символов HEX".into());
        }
        let r = u8::from_str_radix(&value[0..2], 16).map_err(|_| "Некорректный HEX цвет")?;
        let g = u8::from_str_radix(&value[2..4], 16).map_err(|_| "Некорректный HEX цвет")?;
        let b = u8::from_str_radix(&value[4..6], 16).map_err(|_| "Некорректный HEX цвет")?;
        *color = crate::native::rgb(r, g, b);
    }
    if parts.next().is_some() {
        return Err("В коде темы должно быть ровно 10 цветов".into());
    }
    Ok(out)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mixer_states_remain_independent_when_swapped() {
        let mut c = Config::default();
        c.master = 75.;
        c.outputs[0] = -1;
        c.routes[0].params.volume = 40.;
        c.swap_mixer();
        assert_eq!(c.routes.len(), 4);
        assert_eq!(c.master, 100.);
        assert_eq!(c.outputs, [-2; 4]);
        c.master = 130.;
        c.outputs[1] = 7;
        c.routes[1].params.volume = 120.;
        c.swap_mixer();
        assert_eq!(c.master, 75.);
        assert_eq!(c.outputs[0], -1);
        assert_eq!(c.routes[0].params.volume, 40.);
        assert_eq!(c.vbn_mixer.master, 130.);
        assert_eq!(c.vbn_mixer.outputs[1], 7);
        assert_eq!(c.vbn_mixer.routes[1].params.volume, 120.);
    }
    #[test]
    fn disabled_binding_keeps_its_shortcut() {
        let mut c = Config::default();
        let original = c.bindings[0];
        c.binding_enabled[0] = false;
        assert_eq!(c.active_bindings()[0], None);
        assert_eq!(c.bindings[0], original);
        c.binding_enabled[0] = true;
        assert_eq!(c.active_bindings()[0], original);
    }
    #[test]
    fn older_configuration_enables_existing_shortcuts() {
        let mut json = serde_json::to_value(Saved::default()).unwrap();
        json.as_object_mut().unwrap().remove("binding_enabled");
        let saved: Saved = serde_json::from_value(json).unwrap();
        assert_eq!(saved.binding_enabled, [true; 9]);
    }
}
