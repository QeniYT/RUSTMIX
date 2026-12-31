use super::*;

fn tr(v: &View, ru: &'static str, en: &'static str) -> &'static str {
    if v.lang() == 0 {
        ru
    } else {
        en
    }
}

struct S;
impl S {
    fn new(x: i32, y: i32, w: i32, h: i32) -> B {
        B::new(x, y - 95, w, h)
    }
}

fn section(g: &mut Graphics, v: &View, r: B, k: T) {
    panel(g, r);
    label(
        g,
        v,
        B::new(r.x + 8, r.y + 7, r.w - 16, 29),
        k,
        17,
        true,
        true,
    );
    g.fill(B::new(r.x + 12, r.y + 39, r.w - 24, 1), g.pal.edge);
}

fn general(g: &mut Graphics, v: &View, h: &mut Vec<Hit>) {
    let c = v.settings();
    section(g, v, S::new(28, 225, 470, 460), T::General);
    check_button(
        g,
        v,
        h,
        S::new(42, 274, 442, 32),
        v.t(T::Autostart),
        Action::Autostart,
        c.autostart,
    );
    check_button(
        g,
        v,
        h,
        S::new(42, 310, 442, 32),
        v.t(T::TrayClose),
        Action::TrayClose,
        c.close_to_tray,
    );
    label(g, v, S::new(44, 345, 90, 29), T::Theme, 14, true, false);
    for (i, k) in [T::Dark, T::Cyan, T::Olive, T::Light]
        .into_iter()
        .enumerate()
    {
        button(
            g,
            v,
            h,
            S::new(
                42 + (i % 2) as i32 * 223,
                375 + (i / 2) as i32 * 32,
                219,
                29,
            ),
            v.t(k),
            Action::Theme(i),
            c.theme == i,
        );
    }
    label(g, v, S::new(44, 441, 95, 29), T::Language, 14, true, false);
    selector(
        g,
        v,
        h,
        S::new(147, 441, 337, 29),
        LANGUAGES[c.language],
        Pop::Language,
    );
    g.text(
        S::new(44, 474, 95, 30),
        &icon_label(c.language).to_uppercase(),
        13,
        true,
        false,
        g.pal.text,
    );
    for i in 0..crate::config::ICON_COUNT {
        let r = S::new(151 + i as i32 * 66, 474, 30, 30);
        g.icon(v.icons[i], r);
        if c.icon_style == i {
            g.fill(B::new(r.x, r.y + r.h - 2, r.w, 2), g.pal.accent);
        }
        h.push(Hit {
            r,
            action: Action::Icon(i),
        });
    }
    label(g, v, S::new(44, 504, 90, 20), T::Audio, 13, true, false);
    g.fill(S::new(134, 514, 350, 1), g.pal.edge);
    for (y, key, pop, value) in [
        (
            525,
            T::Driver,
            Pop::Driver,
            driver_name(v, c.audio.driver as usize),
        ),
        (553, T::Rate, Pop::Rate, format!("{} Hz", c.audio.rate)),
        (
            581,
            T::Buffer,
            Pop::Buffer,
            format!("{} ms", c.audio.buffer_ms),
        ),
    ] {
        label(g, v, S::new(44, y, 100, 26), key, 13, true, false);
        selector(g, v, h, S::new(147, y, 337, 26), &value, pop);
    }
    for i in 0..3 {
        let name = format!("{} {}", crate::i18n::cable_label(v.lang()), i + 1);
        button(
            g,
            v,
            h,
            S::new(44 + i as i32 * 147, 610, 142, 21),
            &name,
            Action::Cable(i),
            c.cables[i],
        );
    }
    sound_settings(g, v, h);
}

fn theme(g: &mut Graphics, v: &View, h: &mut Vec<Hit>) {
    let c = v.settings();
    section(g, v, S::new(514, 225, 470, 409), T::ThemeEditor);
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
    let colors = c
        .custom_palette
        .unwrap_or_else(|| palette(c.theme).colors());
    for (i, (key, color)) in labels.into_iter().zip(colors).enumerate() {
        let y = 270 + i as i32 * 26;
        label(g, v, S::new(528, y, 228, 24), key, 13, true, false);
        let value = v
            .color_edit
            .filter(|(n, _)| *n == i)
            .map(|(_, s)| format!("{s}_"))
            .unwrap_or_else(|| color_hex(color));
        g.well(S::new(760, y, 145, 24));
        g.text(S::new(766, y, 136, 24), &value, 13, true, false, g.pal.text);
        h.push(Hit {
            r: S::new(760, y, 145, 24),
            action: Action::EditColor(i),
        });
        g.well(S::new(913, y, 55, 24));
        g.fill(S::new(919, y + 5, 43, 14), color);
        h.push(Hit {
            r: S::new(913, y, 55, 24),
            action: Action::Color(i),
        });
    }
    label(
        g,
        v,
        S::new(528, 531, 285, 23),
        T::ThemeCode,
        13,
        true,
        false,
    );
    button(
        g,
        v,
        h,
        S::new(820, 531, 148, 22),
        v.t(T::ThemeReset),
        Action::ResetSection(1),
        false,
    );
    let code = crate::config::encode_palette(&colors);
    let parts: Vec<_> = code.split('-').collect();
    g.well(S::new(528, 554, 440, 34));
    g.text(
        S::new(535, 554, 427, 17),
        &parts[..6].join("-"),
        10,
        true,
        false,
        g.pal.text,
    );
    g.text(
        S::new(535, 571, 427, 17),
        &parts[6..].join("-"),
        10,
        true,
        false,
        g.pal.text,
    );
    for (x, y, k, a) in [
        (528, 592, T::CopyCode, Action::CopyTheme),
        (750, 592, T::PasteCode, Action::PasteTheme),
        (528, 612, T::ImportFile, Action::ImportTheme),
        (750, 612, T::ExportFile, Action::ExportTheme),
    ] {
        button(g, v, h, S::new(x, y, 218, 20), v.t(k), a, false);
    }
}

fn hotkeys(g: &mut Graphics, v: &View, h: &mut Vec<Hit>) {
    let c = v.settings();
    section(g, v, S::new(1000, 225, 472, 409), T::Hotkeys);
    for i in 0..9 {
        let y = 270 + i as i32 * 36;
        g.well(S::new(1013, y + 4, 25, 25));
        if c.binding_enabled[i] && c.bindings[i].is_some() {
            g.checkmark(1019, y + 8 - 95);
        }
        let name = if i == 8 {
            v.t(T::MuteAll).to_owned()
        } else {
            format!("{} {}", v.t(T::Channel), i + 1)
        };
        let size = fit(g, &name, 104, 12, true);
        g.text(
            S::new(1043, y, 104, 33),
            &name.to_uppercase(),
            size,
            true,
            false,
            g.pal.text,
        );
        h.push(Hit {
            r: S::new(1013, y, 135, 33),
            action: Action::ToggleBind(i),
        });
        let value = if v.capture == Some(i) {
            v.t(T::PressKey).into()
        } else {
            crate::keys::describe(c.bindings[i], v.lang())
        };
        button(
            g,
            v,
            h,
            S::new(1150, y, 205, 32),
            &value,
            Action::Bind(i),
            v.capture == Some(i),
        );
        button(
            g,
            v,
            h,
            S::new(1360, y, 98, 32),
            v.t(T::Clear),
            Action::ClearBind(i),
            false,
        );
    }
}

pub fn draw_volume(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, meters: &mut Vec<Meter>) {
    panel(g, B::new(28, 82, 330, 563));
    let p = g.pal;
    label(g, v, B::new(40, 91, 306, 28), T::Volume, 17, true, true);
    for (x, output, channel, value, source) in [
        (46, false, v.selected, v.fader_volume, v.selected),
        (
            198,
            true,
            v.net_out_selected,
            v.send_volume,
            v.cfg.net.send_source[v.net_out_selected].min(3),
        ),
    ] {
        let w = 142;
        g.fill(B::new(x, 129, w, 2), p.edge);
        g.text(
            B::new(x + 2, 128, w - 4, 22),
            &format!(
                "{} · {:02}",
                if output {
                    tr(v, "ОТПРАВКА", "SEND")
                } else {
                    tr(v, "ВХОД", "INPUT")
                },
                channel + 1
            ),
            12,
            true,
            true,
            if (output && v.net_focus_out) || (!output && !v.net_focus_out) {
                p.accent
            } else {
                p.dim
            },
        );
        g.fill(B::new(x, 151, w, 2), p.edge);
        panel(g, B::new(x, 155, w, 306));
        let meter_x = x + 8;
        let track_x = x + 82;
        g.well(B::new(meter_x, 167, 22, 252));
        meters.push(Meter {
            r: B::new(meter_x + 3, 170, 16, 246),
            source: Source::Input(source),
            vertical: true,
        });
        g.well(B::new(track_x, 167, 28, 252));
        for db in [0, -12, -24, -36, -48, -60] {
            let tick_y = 174 + ((0 - db) as f32 / 60. * 231.).round() as i32;
            g.fill(B::new(track_x - 12, tick_y, 8, 1), p.edge);
        }
        let y = 174 + ((1. - volume_position(value)) * 231.).round() as i32;
        g.fill(
            B::new(track_x + 10, y + 11, 7, (411 - (y + 11)).max(0)),
            p.accent,
        );
        g.fader_cap(B::new(track_x - 10, y, 48, 22), true);
        h.push(Hit {
            r: B::new(track_x - 18, 162, 64, 265),
            action: if output {
                Action::VbnOutputFader
            } else {
                Action::VbnInputFader
            },
        });
        g.well(B::new(x + 6, 426, w - 12, 29));
        g.text(
            B::new(x + 6, 426, w - 12, 29),
            &Param::Volume.display(value),
            14,
            true,
            true,
            if (output && v.net_focus_out) || (!output && !v.net_focus_out) {
                p.accent
            } else {
                p.text
            },
        );

        let cx = if output {
            crate::dial::OUTPUT_X
        } else {
            crate::dial::INPUT_X
        };
        let dial_value = if output {
            v.net_dial_position
        } else {
            v.dial_position
        };
        g.text(
            B::new(x, 466, w, 17),
            if output {
                tr(v, "КАНАЛ ОТПРАВКИ", "SEND CHANNEL")
            } else {
                tr(v, "ВХОДЯЩИЙ КАНАЛ", "INPUT CHANNEL")
            },
            10,
            true,
            true,
            p.dim,
        );
        g.selector_knob(cx, crate::dial::SELECTOR_Y, 32, dial_value);
        for n in 0..4 {
            let a = (135. + 270. * n as f32 / 3.).to_radians();
            let tx = cx + (a.cos() * 50.).round() as i32;
            let ty = crate::dial::SELECTOR_Y + (a.sin() * 50.).round() as i32;
            g.text(
                B::new(tx - 8, ty - 8, 16, 16),
                &(n + 1).to_string(),
                11,
                true,
                true,
                if n == channel { p.accent } else { p.dim },
            );
        }
        h.push(Hit {
            r: B::new(cx - 58, crate::dial::SELECTOR_Y - 58, 116, 116),
            action: if output {
                Action::VbnOutputDial
            } else {
                Action::VbnDial
            },
        });
    }
}

fn network(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, meters: &mut Vec<Meter>) {
    panel(g, B::new(370, 82, 1102, 563));
    g.text(
        B::new(382, 88, 1078, 32),
        tr(v, "СЕТЕВОЙ МИКШЕР", "NETWORK MIXER"),
        18,
        true,
        true,
        g.pal.text,
    );
    draw_volume(g, v, h, meters);
    let c = &v.cfg.net;
    button(
        g,
        v,
        h,
        B::new(382, 126, 185, 29),
        if v.net_running {
            tr(v, "СЛУЖБА ВКЛ", "SERVICE ON")
        } else {
            tr(v, "СЛУЖБА ВЫКЛ", "SERVICE OFF")
        },
        Action::NetService,
        v.net_running,
    );
    g.text(
        B::new(580, 126, 120, 29),
        tr(v, "ЛОКАЛЬНЫЙ ПОРТ", "LOCAL PORT"),
        12,
        true,
        true,
        g.pal.text,
    );
    let port = if let Some((4, s)) = v.net_edit {
        format!("{s}_")
    } else {
        c.port.to_string()
    };
    button(
        g,
        v,
        h,
        B::new(705, 126, 115, 29),
        &port,
        Action::NetEdit(4),
        false,
    );
    button(
        g,
        v,
        h,
        B::new(833, 126, 180, 29),
        &format!("{} · {}", tr(v, "ПОИСК", "SEARCH"), v.peers.len()),
        Action::NetSearch(v.net_out_selected),
        false,
    );
    g.text(
        B::new(1025, 126, 430, 29),
        tr(v, "ЛОКАЛЬНАЯ СЕТЬ", "LOCAL NETWORK"),
        12,
        true,
        true,
        g.pal.dim,
    );
    for (x, title) in [
        (380, tr(v, "ВХОДЯЩИЕ ПОТОКИ", "INCOMING STREAMS")),
        (928, tr(v, "ИСХОДЯЩИЕ ПОТОКИ", "OUTGOING STREAMS")),
    ] {
        g.text(B::new(x, 162, 532, 29), title, 16, true, true, g.pal.text);
        g.fill(B::new(x + 6, 191, 520, 1), g.pal.edge);
    }
    for slot in 0..4 {
        let y = 197 + slot as i32 * 110;
        let route = &v.cfg.routes[slot];
        for (x, incoming) in [(380, true), (928, false)] {
            panel(g, B::new(x, y, 532, 104));
            let channel_name = format!("{} {}", v.t(T::Channel), slot + 1);
            if incoming {
                let active = route.params.enabled && !route.params.mute;
                button(
                    g,
                    v,
                    h,
                    B::new(x + 8, y + 5, 120, 28),
                    &channel_name,
                    Action::NetInput(slot),
                    active,
                );
            } else {
                button(
                    g,
                    v,
                    h,
                    B::new(x + 8, y + 5, 120, 28),
                    &channel_name,
                    Action::NetSend(slot),
                    c.send[slot],
                );
            }
            let rate = if incoming {
                if route.source == SourceKind::Network {
                    v.net_stats.incoming[slot]
                } else {
                    None
                }
            } else {
                v.net_stats.outgoing[slot]
            };
            let local = incoming
                && route.source == SourceKind::Device
                && route.device != -2
                && route.params.enabled;
            let status = if rate.is_some() {
                if incoming {
                    tr(v, "ПРИЁМ", "RECEIVING")
                } else {
                    tr(v, "ОТПРАВКА", "SENDING")
                }
            } else if local {
                tr(v, "ЛОКАЛЬНЫЙ", "LOCAL")
            } else if incoming {
                tr(v, "НЕТ СИГНАЛА", "NO SIGNAL")
            } else {
                tr(v, "НЕ ОТПРАВЛЯЕТ", "NOT SENDING")
            };
            g.text(
                B::new(x + 132, y + 5, 155, 28),
                status,
                11,
                true,
                true,
                if rate.is_some() || local {
                    g.pal.green
                } else {
                    g.pal.dim
                },
            );
            let fmt = rate
                .or(if local || !incoming {
                    Some(v.cfg.audio.rate)
                } else {
                    None
                })
                .map(|r| format!("{r} Hz · PCM{} · 2ch", if local { "" } else { "16" }))
                .unwrap_or_else(|| "— Hz · PCM".into());
            g.text(
                B::new(x + 288, y + 5, 233, 28),
                &fmt,
                11,
                true,
                true,
                g.pal.dim,
            );
            if incoming {
                let val = if let Some((_, s)) = v.net_edit.filter(|(n, _)| *n == slot + 5) {
                    format!("{s}_")
                } else if route.source == SourceKind::Network {
                    crate::net::incoming(&c.incoming[slot])
                        .map(|(addr, stream)| {
                            let name = v
                                .peers
                                .iter()
                                .find(|p| p.addr == addr)
                                .map(|p| p.name.clone())
                                .unwrap_or_else(|| addr.to_string());
                            format!("{name} · {} {}", v.t(T::Channel), stream + 1)
                        })
                        .unwrap_or_else(|| v.t(T::Off).into())
                } else {
                    v.device(route.device, true)
                };
                let enabled = route.params.enabled && !route.params.mute;
                selector(
                    g,
                    v,
                    h,
                    B::new(x + 8, y + 36, 360, 29),
                    &val,
                    Pop::NetPeer(slot),
                );
                button(
                    g,
                    v,
                    h,
                    B::new(x + 376, y + 36, 146, 29),
                    "IP : PORT",
                    Action::NetEdit(slot + 5),
                    false,
                );
                g.text(
                    B::new(x + 12, y + 70, 510, 24),
                    &format!(
                        "{}  →  {} {}",
                        if enabled {
                            tr(v, "АКТИВЕН", "ACTIVE")
                        } else {
                            tr(v, "ОТКЛЮЧЁН", "OFF")
                        },
                        v.t(T::Channel),
                        slot + 1
                    ),
                    11,
                    true,
                    false,
                    if enabled { g.pal.green } else { g.pal.dim },
                );
            } else {
                let val = if let Some((_, s)) = v.net_edit.filter(|(n, _)| *n == slot) {
                    format!("{s}_")
                } else if c.targets[slot].is_empty() {
                    v.t(T::Off).into()
                } else {
                    c.targets[slot].clone()
                };
                selector(
                    g,
                    v,
                    h,
                    B::new(x + 8, y + 36, 360, 29),
                    &val,
                    Pop::NetTarget(slot),
                );
                button(
                    g,
                    v,
                    h,
                    B::new(x + 376, y + 36, 146, 29),
                    "IP : PORT",
                    Action::NetEdit(slot),
                    false,
                );
                let source = c.send_source[slot].min(3);
                let name = format!("{} {}", v.t(T::Channel), source + 1);
                selector(
                    g,
                    v,
                    h,
                    B::new(x + 8, y + 70, 245, 25),
                    &name,
                    Pop::NetSource(slot),
                );
                g.text(
                    B::new(x + 265, y + 70, 250, 25),
                    if c.send[slot] {
                        tr(v, "ОТПРАВКА АКТИВНА", "SENDING")
                    } else {
                        tr(v, "ОТПРАВКА ОТКЛЮЧЕНА", "SEND OFF")
                    },
                    11,
                    true,
                    true,
                    if c.send[slot] { g.pal.green } else { g.pal.dim },
                );
            }
        }
    }
}

pub fn render_wide(g: &mut Graphics, v: &View, h: &mut Vec<Hit>, meters: &mut Vec<Meter>) {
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
    g.panel(B::new(8, 8, 1484, 65), false);
    g.text(
        B::new(27, 10, 245, 58),
        "RUSTVBN",
        29,
        true,
        false,
        p.accent,
    );
    let x = 27 + g.text_width("RUSTVBN", 29) + 12;
    g.text(
        B::new(x, 34, 90, 25),
        concat!("v", env!("CARGO_PKG_VERSION")),
        14,
        true,
        false,
        p.accent,
    );

    update_button(g, v, h, B::new(1062, 20, 32, 39));
    button(
        g,
        v,
        h,
        B::new(1100, 20, 150, 39),
        v.t(T::Settings),
        Action::Settings,
        v.page != Page::Main,
    );
    for (index, x) in [(0, 1256), (1, 1294), (2, 1332)] {
        support_button(g, v, h, B::new(x, 20, 32, 39), index);
    }
    g.gear(
        1122,
        39,
        if v.page != Page::Main {
            p.accent
        } else {
            p.text
        },
    );
    button(
        g,
        v,
        h,
        B::new(1378, 20, 40, 39),
        "—",
        Action::Minimize,
        false,
    );
    button(g, v, h, B::new(1426, 20, 40, 39), "×", Action::Close, false);
    if v.page != Page::Main {
        panel(g, B::new(12, 82, 1476, 563));
        label(g, v, B::new(30, 87, 1440, 32), T::Settings, 18, true, true);
        general(g, v, h);
        theme(g, v, h);
        hotkeys(g, v, h);
        for (x, k, a) in [
            (1036, T::Reset, Action::ResetSection(0)),
            (1172, T::Cancel, Action::Cancel),
            (1308, T::Save, Action::Save),
        ] {
            button(g, v, h, B::new(x, 597, 128, 32), v.t(k), a, false);
        }
    } else {
        network(g, v, h, meters);
    }
    panel(g, B::new(12, 655, 1476, 135));
    label(g, v, B::new(12, 660, 698, 22), T::Outputs, 15, true, true);
    for i in 0..4 {
        let x = 32 + (i % 2) as i32 * 335;
        let y = 692 + (i / 2) as i32 * 42;
        selector(
            g,
            v,
            h,
            B::new(x, y, 284, 30),
            &format!(
                "{} {} · {}",
                v.t(T::Channel),
                i + 1,
                v.device(v.cfg.outputs[i], false)
            ),
            Pop::Output(i),
        );
        button(
            g,
            v,
            h,
            B::new(x + 289, y, 34, 30),
            if v.cfg.outputs[i] == -2 { "+" } else { "−" },
            Action::OutputOn(i),
            v.cfg.outputs[i] != -2,
        );
    }
    g.fill(B::new(710, 684, 1, 92), p.edge);
    label(g, v, B::new(725, 660, 475, 22), T::Master, 15, true, true);
    g.well(B::new(730, 702, 325, 15));
    let w = (v.cfg.master / 200. * 300.).round() as i32;
    g.fill(B::new(735, 707, w, 5), p.accent);
    g.fader_cap(B::new(725 + w, 692, 25, 33), false);
    h.push(Hit {
        r: B::new(725, 690, 330, 38),
        action: Action::Knob(Param::Master),
    });
    g.well(B::new(1065, 694, 125, 29));
    g.text(
        B::new(1065, 694, 125, 29),
        &Param::Master.display(v.cfg.master),
        14,
        true,
        true,
        p.accent,
    );
    meters.push(Meter {
        r: B::new(730, 740, 460, 28),
        source: Source::Master,
        vertical: false,
    });
    g.well(B::new(1210, 668, 263, 111));
    h.push(Hit {
        r: B::new(1210, 668, 263, 111),
        action: Action::Lcd,
    });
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
        B::new(390, 800, 650, 38),
        &v.status.to_uppercase(),
        13,
        true,
        false,
        p.dim,
    );
    if v.vbn || v.page != Page::Main {
        let r = B::new(1240, 798, 233, 42);
        g.red_surface(r, v.pressed == Some(Action::Vbn(false)));
        g.text(r, "RUSTMIX", 15, true, true, p.text);
        h.push(Hit {
            r,
            action: Action::ReturnMixer,
        });
    }
}

fn draw_flappy(g: &mut Graphics, game: crate::game::FlappySnapshot, green: u32, elapsed_ms: u64) {
    g.text(
        B::new(1225, 679, 236, 15),
        &format!("FLAPPY  {:04}", game.score),
        11,
        true,
        false,
        green,
    );
    let top = 691;
    let ground = 751;
    for pipe in game.pipes {
        let x = 1225 + pipe.x.round() as i32;
        let gap_top = (top as f32 + pipe.gap_y - 13.).round() as i32;
        let gap_bottom = (top as f32 + pipe.gap_y + 13.).round() as i32;
        if x >= 1225 && x <= 1450 {
            let upper_h = (gap_top - top).max(0);
            let lower_h = (ground - gap_bottom).max(0);
            g.fill(B::new(x + 2, top, 9, upper_h), green);
            g.fill(B::new(x, gap_top - 4, 13, 4), green);
            g.fill(B::new(x + 2, gap_bottom, 9, lower_h), green);
            g.fill(B::new(x, gap_bottom, 13, 4), green);
        }
    }
    g.fill(B::new(1225, ground, 236, 2), green);
    let bird_x = 1266;
    let bird_y = top + game.bird_y.round() as i32 - 4;
    g.fill(B::new(bird_x + 2, bird_y + 1, 8, 7), green);
    g.fill(B::new(bird_x + 4, bird_y, 5, 6), green);
    g.fill(B::new(bird_x + 9, bird_y + 3, 5, 3), green);
    let wing_y = if elapsed_ms / 120 % 2 == 0 {
        bird_y + 4
    } else {
        bird_y + 2
    };
    g.fill(B::new(bird_x + 3, wing_y, 4, 2), 0x00162319);
    g.fill(B::new(bird_x + 8, bird_y + 2, 2, 2), 0x00162319);
    let hint = match game.phase {
        crate::game::Phase::Ready => "SPACE / W TO START",
        crate::game::Phase::Over => "CRASHED  ·  SPACE TO RETRY",
        crate::game::Phase::Playing => "SPACE / W / UP  ·  FLAP",
    };
    g.text(B::new(1225, 753, 236, 16), hint, 9, true, true, green);
}

fn draw_snake(g: &mut Graphics, game: crate::game::SnakeSnapshot, green: u32, elapsed_ms: u64) {
    g.text(
        B::new(1225, 679, 236, 15),
        &format!("SNAKE  {:04}", game.score),
        11,
        true,
        false,
        green,
    );
    let x0 = 1227;
    let y0 = 696;
    g.fill(B::new(x0 - 1, y0 - 1, 234, 1), 0x00304b36);
    g.fill(B::new(x0 - 1, y0 + 48, 234, 1), 0x00304b36);
    g.fill(B::new(x0 - 1, y0 - 1, 1, 50), 0x00304b36);
    g.fill(B::new(x0 + 232, y0 - 1, 1, 50), 0x00304b36);
    let food_x = x0 + game.food.x as i32 * 8 + 4;
    let food_y = y0 + game.food.y as i32 * 8 + 4;
    if elapsed_ms / 260 % 2 == 0 {
        g.circle(food_x, food_y, 3, green);
    } else {
        g.fill(B::new(food_x - 2, food_y - 2, 4, 4), green);
    }
    for (i, segment) in game.segments[..game.len].iter().enumerate().rev() {
        let x = x0 + segment.x as i32 * 8;
        let y = y0 + segment.y as i32 * 8;
        if i == 0 {
            g.fill(B::new(x + 1, y + 1, 6, 6), green);
            let eye = 0x00162319;
            match game.direction {
                crate::game::Direction::Right => {
                    g.fill(B::new(x + 5, y + 2, 1, 1), eye);
                    g.fill(B::new(x + 5, y + 5, 1, 1), eye);
                }
                crate::game::Direction::Left => {
                    g.fill(B::new(x + 2, y + 2, 1, 1), eye);
                    g.fill(B::new(x + 2, y + 5, 1, 1), eye);
                }
                crate::game::Direction::Up => {
                    g.fill(B::new(x + 2, y + 2, 1, 1), eye);
                    g.fill(B::new(x + 5, y + 2, 1, 1), eye);
                }
                crate::game::Direction::Down => {
                    g.fill(B::new(x + 2, y + 5, 1, 1), eye);
                    g.fill(B::new(x + 5, y + 5, 1, 1), eye);
                }
            }
        } else {
            g.fill(B::new(x + 2, y + 2, 4, 4), green);
        }
    }
    let hint = match game.phase {
        crate::game::Phase::Ready => "ARROWS / WASD TO START",
        crate::game::Phase::Over if game.won => "ALL FOOD EATEN  ·  MOVE TO REPLAY",
        crate::game::Phase::Over => "CRASHED  ·  MOVE TO REPLAY",
        crate::game::Phase::Playing => "ARROWS / WASD  ·  TURN",
    };
    g.text(B::new(1225, 753, 236, 16), hint, 9, true, true, green);
}

fn reflect_motion(distance: f32, span: f32) -> i32 {
    let phase = distance.rem_euclid(span * 2.);
    if phase <= span {
        phase.round() as i32
    } else {
        (span * 2. - phase).round() as i32
    }
}

fn draw_dvd(g: &mut Graphics, elapsed_ms: u64, green: u32) {
    let w = 66;
    let h = 34;
    let x = 1225 + reflect_motion(elapsed_ms as f32 * 0.043 + 37., (236 - w) as f32);
    let y = 681 + reflect_motion(elapsed_ms as f32 * 0.031 + 19., (90 - h) as f32);
    g.fill(B::new(x, y, w, h), green);
    g.fill(B::new(x + 2, y + 2, w - 4, h - 4), 0x00162319);
    g.text(
        B::new(x + 3, y + 2, w - 6, 21),
        "DVD",
        20,
        true,
        true,
        green,
    );
    g.fill(B::new(x + 13, y + 23, w - 26, 1), green);
    g.text(
        B::new(x + 3, y + 24, w - 6, 8),
        "VIDEO",
        7,
        true,
        true,
        green,
    );
}

fn cat_hash(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9e37_79b9_7f4a_7c15);
    value = (value ^ (value >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    value ^ (value >> 31)
}

fn cat_waypoint(cycle: u64, session_seed: u64) -> (i32, i32) {
    let value = cat_hash(cycle ^ session_seed);
    (
        1225 + (value % 157) as i32,
        681 + ((value >> 24) % 50) as i32,
    )
}

fn draw_cat_sprite(
    g: &mut Graphics,
    sprite: &[&str; 10],
    x: i32,
    y: i32,
    face_left: bool,
    green: u32,
) {
    for (row, line) in sprite.iter().enumerate() {
        for col in 0..20 {
            if line.as_bytes().get(col) == Some(&b'#') {
                let draw_col = if face_left { 19 - col } else { col };
                g.fill(
                    B::new(x + draw_col as i32 * 4, y + row as i32 * 4, 4, 4),
                    green,
                );
            }
        }
    }
}

fn draw_cat(g: &mut Graphics, elapsed_ms: u64, green: u32) {
    static SESSION_SEED: std::sync::OnceLock<u64> = std::sync::OnceLock::new();
    const RUN: [[&str; 10]; 4] = [
        [
            "             #  #  ",
            "            ## ##  ",
            "            #####  ",
            "   #       ## # #  ",
            "  # ########### ## ",
            "  ################ ",
            "   ##############  ",
            "     ###  ####     ",
            "     ##     ###    ",
            "    ###       ##   ",
        ],
        [
            "             #  #  ",
            "            ## ##  ",
            "            #####  ",
            "  ##       ## # #  ",
            "  # ########### ## ",
            "  ################ ",
            "   ##############  ",
            "      #### ###     ",
            "        ##    ##   ",
            "       ###   ###   ",
        ],
        [
            "             #  #  ",
            "            ## ##  ",
            "            #####  ",
            "   #       ## # #  ",
            "  # ########### ## ",
            "  ################ ",
            "   ##############  ",
            "      ###  ####    ",
            "     ##     ##     ",
            "    ###     ###    ",
        ],
        [
            "             #  #  ",
            "            ## ##  ",
            "            #####  ",
            "  ##       ## # #  ",
            "  # ########### ## ",
            "  ################ ",
            "   ##############  ",
            "     ####  ###     ",
            "    ##    ##       ",
            "   ###   ###       ",
        ],
    ];
    const SIT: [&str; 10] = [
        "             #  #  ",
        "            ## ##  ",
        "            #####  ",
        "    #      ## # #  ",
        "   # ############  ",
        "   ##############  ",
        "    ############   ",
        "      ########     ",
        "      ########     ",
        "      #######      ",
    ];
    const SIT_TAIL: [&str; 10] = [
        "             #  #  ",
        "            ## ##  ",
        "            #####  ",
        "    #      ## # #  ",
        "   # ############  ",
        "   ##############  ",
        "    ############   ",
        "      ########     ",
        "      #######      ",
        "     ########      ",
    ];

    const CYCLE_MS: u64 = 16_000;
    let session_seed = *SESSION_SEED.get_or_init(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64
    });
    let cycle = elapsed_ms / CYCLE_MS;
    let local = elapsed_ms % CYCLE_MS;
    let seed = cat_hash(cycle ^ session_seed);
    let travel_ms = 2_700 + seed % 1_900;
    let sit_ms = 2_100 + (seed >> 12) % 1_700;
    let wash_ms = 1_700 + (seed >> 24) % 1_600;
    let start = cat_waypoint(cycle.wrapping_sub(1), session_seed);
    let end = cat_waypoint(cycle, session_seed);
    let face_left = end.0 < start.0;
    let (x, y, pose) = if local < travel_ms {
        let t = local as f32 / travel_ms as f32;
        let eased = t * t * (3. - 2. * t);
        (
            (start.0 as f32 + (end.0 - start.0) as f32 * eased).round() as i32,
            (start.1 as f32 + (end.1 - start.1) as f32 * eased).round() as i32,
            0,
        )
    } else {
        let rest = local - travel_ms;
        let pose = if rest < sit_ms {
            1
        } else if rest < sit_ms + wash_ms {
            2
        } else {
            3
        };
        (end.0, end.1, pose)
    };

    match pose {
        0 => {
            let frame = &RUN[((elapsed_ms / 210) % RUN.len() as u64) as usize];
            draw_cat_sprite(g, frame, x, y, face_left, green);
        }
        1 => {
            let sprite = if elapsed_ms / 540 % 2 == 0 {
                &SIT
            } else {
                &SIT_TAIL
            };
            draw_cat_sprite(g, sprite, x, y, face_left, green);
        }
        2 => {
            draw_cat_sprite(g, &SIT, x, y, face_left, green);
            let paw_x = if face_left { x + 17 } else { x + 55 };
            let paw_y = y + if elapsed_ms / 260 % 2 == 0 { 8 } else { 12 };
            g.fill(B::new(paw_x, paw_y, 4, 8), green);
            g.fill(
                B::new(paw_x + if face_left { 4 } else { -4 }, paw_y + 4, 4, 4),
                green,
            );
        }
        _ => draw_cat_sprite(g, &SIT, x, y, face_left, green),
    }
}

pub fn draw_lcd(g: &mut Graphics, v: &View, elapsed_ms: u64) {
    if !v.vbn {
        return;
    }
    let green = 0x0065c77a;
    g.fill(B::new(1218, 676, 247, 95), 0x00162319);
    for y in (678..770).step_by(4) {
        g.fill(B::new(1220, y, 243, 1), 0x001b2b1e);
    }
    if v.lcd_mode == 5 {
        let game = v.game;
        g.text(
            B::new(1225, 679, 120, 16),
            &format!("CROC {:04}", game.score),
            11,
            true,
            false,
            green,
        );
        g.fill(B::new(1225, 751, 236, 2), green);
        for (i, &obstacle) in game.obstacles.iter().enumerate() {
            let x = 1225 + obstacle.round() as i32;
            if x >= 1225 && x + 12 <= 1461 {
                let height = if i == 0 { 14 } else { 11 };
                g.fill(B::new(x + 4, 751 - height, 4, height), green);
                g.fill(B::new(x, 751 - height + 4, 5, 3), green);
                g.fill(B::new(x + 7, 751 - height + 7, 5, 3), green);
                g.fill(B::new(x + 2, 751 - height + 1, 3, 4), green);
            }
        }
        // A compact original pixel runner, sized for the tiny LCD.
        let running = game.phase == crate::game::Phase::Playing && game.height <= 0.01;
        let legs_a = ["   ## ##  ", "  ### ### "];
        let legs_b = ["  ### ### ", "   ## ##  "];
        let legs = if game.score % 2 == 0 {
            &legs_a
        } else {
            &legs_b
        };
        let sprite = [
            "    ####  ",
            "  ########",
            " #########",
            "  ###     ",
            " #########",
            if running { legs[0] } else { "   ####   " },
        ];
        let y = 737 - game.height.round() as i32;
        for (row, line) in sprite.iter().enumerate() {
            for (col, pixel) in line.bytes().enumerate() {
                if pixel == b'#' {
                    g.fill(
                        B::new(1252 + col as i32 * 2, y + row as i32 * 2, 2, 2),
                        green,
                    );
                }
            }
        }
        let hint = match game.phase {
            crate::game::Phase::Ready => "W START",
            crate::game::Phase::Over => "GAME OVER  W RESTART",
            crate::game::Phase::Playing => "W / UP    S / DOWN",
        };
        g.text(B::new(1225, 753, 236, 16), hint, 10, true, true, green);
    } else if v.lcd_mode == 4 {
        g.text(
            B::new(1225, 679, 236, 14),
            tr(v, "ЖУРНАЛ СОБЫТИЙ ПРИЛОЖЕНИЯ", "APPLICATION EVENT LOG"),
            9,
            true,
            false,
            green,
        );
        if v.lcd_lines.is_empty() {
            g.text(
                B::new(1225, 709, 236, 18),
                tr(v, "Журнал пока пуст", "No app events yet"),
                11,
                false,
                false,
                green,
            );
        } else {
            for (i, line) in v.lcd_lines.iter().rev().take(4).enumerate() {
                let size = fit(g, line, 236, 10, false);
                g.text(
                    B::new(1225, 698 + i as i32 * 17, 236, 16),
                    line,
                    size,
                    false,
                    false,
                    green,
                );
            }
        }
    } else if v.lcd_mode == 1 {
        draw_flappy(g, v.game.flappy, green, elapsed_ms);
    } else if v.lcd_mode == 2 {
        draw_snake(g, v.game.snake, green, elapsed_ms);
    } else if v.lcd_mode == 3 {
        draw_dvd(g, elapsed_ms, green);
    } else {
        draw_cat(g, elapsed_ms, green);
    }
}
