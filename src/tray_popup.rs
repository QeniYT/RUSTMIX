use super::*;

const CLASS: &str = "RustMixTrayPopup";
const RUST_TAB: usize = 32;
const VBN_TAB: usize = 33;
const RUST_ROWS: &[usize] = &[31, 20, 21, 22, 23, 24, 30, 1, 3];
const VBN_ROWS: &[usize] = &[31, 20, 21, 22, 23, 24, 30, 1, 3];
fn rows(vbn: bool) -> &'static [usize] {
    if vbn {
        VBN_ROWS
    } else {
        RUST_ROWS
    }
}
fn tab_bounds(scale: f32) -> [(i32, i32); 2] {
    let px = |n: i32| (n as f32 * scale).round() as i32;
    [(px(8), px(147)), (px(153), px(292))]
}

#[repr(C)]
struct MonitorInfo {
    size: u32,
    monitor: R,
    work: R,
    flags: u32,
}
#[repr(C)]
struct MouseTrack {
    size: u32,
    flags: u32,
    hwnd: H,
    hover_time: u32,
}
#[link(name = "user32")]
extern "system" {
    fn MonitorFromPoint(point: Point, flags: u32) -> H;
    fn GetMonitorInfoW(monitor: H, info: *mut MonitorInfo) -> i32;
    fn TrackMouseEvent(event: *mut MouseTrack) -> i32;
}
#[link(name = "gdi32")]
extern "system" {
    fn CreateRoundRectRgn(l: i32, t: i32, r: i32, b: i32, w: i32, h: i32) -> H;
    fn FillRgn(dc: H, region: H, brush: H) -> i32;
}

pub(super) fn register(instance: H) -> bool {
    let name = wide(CLASS);
    let class = WClass {
        style: 0,
        proc: Some(wndproc),
        cls_extra: 0,
        win_extra: 0,
        instance,
        icon: 0,
        cursor: unsafe { LoadCursorW(0, 32512usize as *const u16) },
        brush: 0,
        menu: null(),
        name: name.as_ptr(),
    };
    unsafe { RegisterClassW(&class) != 0 }
}

fn row_height(id: usize, scale: f32) -> i32 {
    let height = match id {
        31 => 50.,
        30 => 10.,
        1 | 3 => 34.,
        _ => 56.,
    };
    (height * scale).round() as i32
}
fn size(scale: f32, vbn: bool) -> (i32, i32) {
    (
        (300. * scale).round() as i32,
        rows(vbn).iter().map(|&id| row_height(id, scale)).sum(),
    )
}
fn row_at(x: i32, y: i32, scale: f32, vbn: bool) -> Option<usize> {
    let (width, height) = size(scale, vbn);
    if x < 0 || x >= width || y < 0 || y >= height {
        return None;
    }
    let mut top = 0;
    for &id in rows(vbn) {
        let bottom = top + row_height(id, scale);
        let found = y >= top && y < bottom;
        if found && id == 31 {
            let pad = (5. * scale).round() as i32;
            if y < top + pad || y >= bottom - pad {
                return None;
            }
            return tab_bounds(scale)
                .iter()
                .position(|&(l, r)| x >= l && x < r)
                .map(|i| if i == 0 { RUST_TAB } else { VBN_TAB });
        }
        if found {
            return Some(id);
        }
        top = bottom;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tabs_and_channel_rows_match_the_selected_mixer() {
        for scale in [0.7, 1., 1.5] {
            assert_eq!(
                row_at((40. * scale) as i32, (25. * scale) as i32, scale, false),
                Some(RUST_TAB)
            );
            assert_eq!(
                row_at((200. * scale) as i32, (25. * scale) as i32, scale, true),
                Some(VBN_TAB)
            );
            assert_eq!(
                row_at((150. * scale) as i32, (25. * scale) as i32, scale, true),
                None
            );
            assert!(!rows(false).contains(&28));
            assert!(rows(false).contains(&24));
            assert!(!rows(true).contains(&28));
            assert_eq!(size(scale, false).1, size(scale, true).1);
        }
    }
}

impl App {
    fn tray_item_enabled(&self, id: usize) -> bool {
        match id {
            20 | 1 | 3 | RUST_TAB | VBN_TAB => true,
            21..=24 => id - 21 < self.tray_routes().len(),
            _ => false,
        }
    }
    fn tray_routes(&self) -> &[Route] {
        if self.tray_vbn == self.vbn {
            &self.cfg.routes
        } else {
            &self.cfg.vbn_mixer.routes
        }
    }
    fn tray_sync_other(&self) {
        let m = &self.cfg.vbn_mixer;
        let mut params = [Params::default(); 8];
        for (i, r) in m.routes.iter().enumerate() {
            params[i] = r.params;
        }
        *self.other_shared.params.lock().unwrap() = params;
        *self.other_shared.master.lock().unwrap() = if m.master_mute { 0. } else { m.master };
    }
    fn tray_select_mixer(&mut self, vbn: bool) {
        if self.tray_vbn == vbn {
            return;
        }
        self.tray_vbn = vbn;
        self.tray_wheel = 0;
        self.cue(sound::Cue::Click);
        unsafe {
            if self.tray_popup == 0 {
                return;
            }
            let mut r = R::default();
            if GetWindowRect(self.tray_popup, &mut r) != 0 {
                let (w, h) = size(self.tray_scale, vbn);
                let mut cursor = Point::default();
                GetCursorPos(&mut cursor);
                let mut info = MonitorInfo {
                    size: std::mem::size_of::<MonitorInfo>() as u32,
                    monitor: R::default(),
                    work: R {
                        l: 0,
                        t: 0,
                        r: 1280,
                        b: 900,
                    },
                    flags: 0,
                };
                let monitor = MonitorFromPoint(cursor, 2);
                if monitor == 0 || GetMonitorInfoW(monitor, &mut info) == 0 {
                    SystemParametersInfoW(0x30, 0, (&mut info.work as *mut R).cast(), 0);
                }
                let work = info.work;
                let y = if r.b >= work.b - 12 { r.b - h } else { r.t };
                SetWindowPos(
                    self.tray_popup,
                    0,
                    r.l.clamp(work.l, (work.r - w).max(work.l)),
                    y.clamp(work.t, (work.b - h).max(work.t)),
                    w,
                    h,
                    0x0014,
                );
            }
            InvalidateRect(self.tray_popup, null(), 0);
        }
    }
    pub(super) fn close_tray_popup(&mut self) {
        if self.tray_popup != 0 {
            let hwnd = std::mem::replace(&mut self.tray_popup, 0);
            self.tray_hover = None;
            self.tray_pressed = None;
            self.tray_wheel = 0;
            unsafe { DestroyWindow(hwnd) };
        }
    }
    pub(super) fn tray_menu(&mut self) {
        if self.tray_popup != 0 {
            self.close_tray_popup();
            return;
        }
        unsafe {
            let mut cursor = Point::default();
            GetCursorPos(&mut cursor);
            let mut info = MonitorInfo {
                size: std::mem::size_of::<MonitorInfo>() as u32,
                monitor: R::default(),
                work: R {
                    l: 0,
                    t: 0,
                    r: 1280,
                    b: 900,
                },
                flags: 0,
            };
            let monitor = MonitorFromPoint(cursor, 2);
            if monitor == 0 || GetMonitorInfoW(monitor, &mut info) == 0 {
                SystemParametersInfoW(0x30, 0, (&mut info.work as *mut R).cast(), 0);
            }
            self.tray_scale = self.graphics.scale.max(0.7);
            let (width, height) = size(self.tray_scale, self.tray_vbn);
            let work = info.work;
            let x = cursor.x.clamp(work.l, (work.r - width).max(work.l));
            let y = if cursor.y + height <= work.b {
                cursor.y
            } else {
                cursor.y - height
            }
            .clamp(work.t, (work.b - height).max(work.t));
            let hwnd = CreateWindowExW(
                0x0000_0080 | 0x0000_0008,
                wide(CLASS).as_ptr(),
                wide("RUST MIX").as_ptr(),
                0x8000_0000,
                x,
                y,
                width,
                height,
                0,
                0,
                GetModuleHandleW(null()),
                null_mut(),
            );
            if hwnd == 0 {
                return;
            }
            self.tray_popup = hwnd;
            self.tray_hover = None;
            self.tray_pressed = None;
            self.tray_wheel = 0;
            native::suppress_dwm_border(hwnd);
            ShowWindow(hwnd, 5);
            SetForegroundWindow(hwnd);
            InvalidateRect(hwnd, null(), 0);
        }
    }
    fn tray_action(&mut self, id: usize) {
        match id {
            RUST_TAB | VBN_TAB => self.tray_select_mixer(id == VBN_TAB),
            20 if self.tray_vbn == self.vbn => self.toggle_master(),
            20 => {
                self.cfg.vbn_mixer.master_mute = !self.cfg.vbn_mixer.master_mute;
                self.tray_sync_other();
                self.changed();
                self.cue(sound::Cue::Switch);
            }
            21..=24 => {
                let active = self.tray_vbn == self.vbn;
                let routes = if active {
                    &mut self.cfg.routes
                } else {
                    &mut self.cfg.vbn_mixer.routes
                };
                if let Some(route) = routes.get_mut(id - 21) {
                    let needs_restart = !route.params.enabled;
                    if needs_restart {
                        route.params.enabled = true;
                        route.params.mute = false;
                    } else {
                        route.params.mute = !route.params.mute;
                    }
                    if active {
                        self.changed();
                        if needs_restart {
                            self.restart();
                        }
                    } else {
                        self.tray_sync_other();
                        self.changed();
                        if needs_restart {
                            self.restart_other();
                        }
                    }
                    self.cue(sound::Cue::Switch);
                }
            }
            1 => {
                self.close_tray_popup();
                self.show();
            }
            3 => {
                self.close_tray_popup();
                self.quit();
            }
            _ => {}
        }
        if self.tray_popup != 0 {
            unsafe { InvalidateRect(self.tray_popup, null(), 0) };
        }
    }
    fn tray_volume(&mut self, id: usize, delta: i32) {
        let active = self.tray_vbn == self.vbn;
        let (master, routes) = if active {
            (&mut self.cfg.master, &mut self.cfg.routes)
        } else {
            (
                &mut self.cfg.vbn_mixer.master,
                &mut self.cfg.vbn_mixer.routes,
            )
        };
        let value = match id {
            20 => master,
            21..=24 => match routes.get_mut(id - 21) {
                Some(route) => &mut route.params.volume,
                None => return,
            },
            _ => return,
        };
        let next = (*value + delta as f32 * 5.).clamp(0., 200.);
        if (*value - next).abs() > 0.001 {
            *value = next;
            if !active {
                self.tray_sync_other();
            }
            self.changed();
        }
    }
    fn paint_tray(&self, hwnd: H) {
        unsafe {
            let mut paint: Paint = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut paint);
            let c = self.draft.as_ref().unwrap_or(&self.cfg);
            let p = c
                .custom_palette
                .map(Palette::from_colors)
                .unwrap_or_else(|| palette(c.theme));
            let scale = self.tray_scale;
            let px = |n: i32| (n as f32 * scale).round() as i32;
            let rect = |l, t, r, b| R { l, t, r, b };
            let fill = |r: R, color: u32| {
                let brush = CreateSolidBrush(color);
                if brush != 0 {
                    FillRect(dc, &r, brush);
                    DeleteObject(brush);
                }
            };
            let round = |r: R, color: u32, radius: i32| {
                let region = CreateRoundRectRgn(r.l, r.t, r.r + 1, r.b + 1, px(radius), px(radius));
                let brush = CreateSolidBrush(color);
                if region != 0 && brush != 0 {
                    FillRgn(dc, region, brush);
                }
                if region != 0 {
                    DeleteObject(region);
                }
                if brush != 0 {
                    DeleteObject(brush);
                }
            };
            let draw_text = |s: &str, mut r: R, color: u32| {
                SetTextColor(dc, color);
                let text = wide(s);
                DrawTextW(
                    dc,
                    text.as_ptr(),
                    (text.len() - 1) as i32,
                    &mut r,
                    0x20 | 0x4 | 0x800 | 0x8000 | if c.language == 14 { 0x0002_0000 } else { 0 },
                );
            };
            let (width, height) = size(scale, self.tray_vbn);
            fill(rect(0, 0, width, height), p.panel);
            let face = wide(match c.language {
                3 => "Microsoft YaHei UI",
                6 => "Yu Gothic UI",
                7 => "Malgun Gothic",
                8 => "Nirmala UI",
                12 => "Microsoft JhengHei UI",
                14 => "Tahoma",
                15 => "Leelawadee UI",
                _ => "JetBrains Mono",
            });
            let font = CreateFontW(
                -px(14).max(10),
                0,
                0,
                0,
                700,
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                face.as_ptr(),
            );
            let old = if font != 0 { SelectObject(dc, font) } else { 0 };
            SetBkMode(dc, 1);
            let mut top = 0;
            for &id in rows(self.tray_vbn) {
                let bottom = top + row_height(id, scale);
                let (t, b) = (top, bottom);
                top = bottom;
                if id == 31 {
                    for (i, (l, r)) in tab_bounds(scale).into_iter().enumerate() {
                        let tab_id = if i == 0 { RUST_TAB } else { VBN_TAB };
                        let selected = self.tray_vbn == (i == 1);
                        let pressed = self.tray_pressed == Some(tab_id);
                        let hover = self.tray_hover == Some(tab_id);
                        round(rect(l, t + px(5), r, b - px(5)), p.edge, 7);
                        round(
                            rect(l + px(1), t + px(6), r - px(1), b - px(6)),
                            if pressed {
                                p.well
                            } else if selected || hover {
                                p.hi
                            } else {
                                p.panel
                            },
                            6,
                        );
                        if selected {
                            fill(rect(l + px(13), b - px(9), r - px(13), b - px(7)), p.accent);
                        }
                        let text = wide(if i == 0 { "RUST MIX" } else { "RUSTVBN" });
                        let mut area = rect(l, t + px(1), r, b - px(2));
                        SetTextColor(dc, if selected || hover { p.accent } else { p.dim });
                        DrawTextW(
                            dc,
                            text.as_ptr(),
                            (text.len() - 1) as i32,
                            &mut area,
                            0x1 | 0x20 | 0x4 | 0x800 | 0x8000,
                        );
                    }
                    fill(rect(px(12), b - 1, width - px(12), b), p.edge);
                    continue;
                }
                if id == 30 {
                    fill(
                        rect(px(12), (t + b) / 2, width - px(12), (t + b) / 2 + 1),
                        p.edge,
                    );
                    continue;
                }
                let enabled = self.tray_item_enabled(id);
                let hover = enabled && self.tray_hover == Some(id);
                let pressed = self.tray_pressed == Some(id);
                if hover || pressed {
                    round(
                        rect(px(6), t + px(2), width - px(6), b - px(2)),
                        if pressed { p.well } else { p.hi },
                        8,
                    );
                    if hover {
                        fill(rect(px(8), t + px(9), px(10), b - px(9)), p.accent);
                    }
                }
                let label = match id {
                    20 => i18n::text(c.language, T::Master).to_owned(),
                    21..=24 => format!("{} {}", i18n::text(c.language, T::Channel), id - 20),
                    1 => i18n::text(c.language, T::Open).to_owned(),
                    3 => i18n::text(c.language, T::Exit).to_owned(),
                    _ => continue,
                }
                .to_uppercase();
                let color = if enabled { p.text } else { p.dim };
                if id == 20 || (21..=24).contains(&id) {
                    let active = self.tray_vbn == self.vbn;
                    let (muted, volume) = if id == 20 {
                        if active {
                            (self.cfg.master_mute, self.cfg.master)
                        } else {
                            (self.cfg.vbn_mixer.master_mute, self.cfg.vbn_mixer.master)
                        }
                    } else {
                        self.tray_routes().get(id - 21).map_or((true, 0.), |r| {
                            (r.params.mute || !r.params.enabled, r.params.volume)
                        })
                    };
                    draw_text(
                        &label,
                        rect(px(17), t + px(3), width - px(60), t + px(28)),
                        color,
                    );
                    let bar_x = px(17);
                    let bar_y = t + px(35);
                    let segments = ((volume / 100.).clamp(0., 1.) * 12.).round() as i32;
                    for k in 0..12 {
                        let x = bar_x + px(k * 8);
                        fill(
                            rect(x, bar_y, x + px(6).max(1), bar_y + px(6).max(1)),
                            if enabled && !muted && k < segments {
                                p.green
                            } else {
                                p.edge
                            },
                        );
                    }
                    draw_text(
                        &format!("{volume:.0}%"),
                        rect(px(120), t + px(27), width - px(53), b - px(5)),
                        color,
                    );
                    let sx = width - px(48);
                    let sy = (t + b - px(18)) / 2;
                    round(
                        rect(sx, sy, sx + px(32), sy + px(18)),
                        if !enabled {
                            p.well
                        } else if muted {
                            p.edge
                        } else {
                            p.green
                        },
                        6,
                    );
                    let kx = if muted || !enabled {
                        sx + px(3)
                    } else {
                        sx + px(18)
                    };
                    round(rect(kx, sy + px(3), kx + px(11), sy + px(15)), color, 4);
                } else {
                    draw_text(&label, rect(px(17), t, width - px(16), b), color);
                }
            }
            if old != 0 {
                SelectObject(dc, old);
            }
            if font != 0 {
                DeleteObject(font);
            }
            EndPaint(hwnd, &paint);
        }
    }
}

unsafe extern "system" fn wndproc(hwnd: H, msg: u32, w: usize, l: isize) -> isize {
    if APP.is_null() {
        return DefWindowProcW(hwnd, msg, w, l);
    }
    let app = &mut *APP;
    match msg {
        0x000f => {
            app.paint_tray(hwnd);
            return 0;
        }
        0x0014 | 0x0085 => return 1,
        0x0083 => return 0,
        0x0006 if w & 0xffff == 0 => {
            PostMessageW(hwnd, 0x0010, 0, 0);
            return 0;
        }
        0x0200 => {
            let (x, y) = xy(l);
            let hover =
                row_at(x, y, app.tray_scale, app.tray_vbn).filter(|&id| app.tray_item_enabled(id));
            if hover != app.tray_hover {
                app.tray_hover = hover;
                app.tray_wheel = 0;
                InvalidateRect(hwnd, null(), 0);
            }
            let mut track = MouseTrack {
                size: std::mem::size_of::<MouseTrack>() as u32,
                flags: 2,
                hwnd,
                hover_time: 0,
            };
            TrackMouseEvent(&mut track);
            return 0;
        }
        0x02a3 => {
            app.tray_hover = None;
            app.tray_pressed = None;
            app.tray_wheel = 0;
            InvalidateRect(hwnd, null(), 0);
            return 0;
        }
        0x0201 => {
            let (x, y) = xy(l);
            app.tray_pressed =
                row_at(x, y, app.tray_scale, app.tray_vbn).filter(|&id| app.tray_item_enabled(id));
            InvalidateRect(hwnd, null(), 0);
            return 0;
        }
        0x0202 => {
            let (x, y) = xy(l);
            let pressed = app.tray_pressed.take();
            if pressed.is_some() && pressed == row_at(x, y, app.tray_scale, app.tray_vbn) {
                app.tray_action(pressed.unwrap());
            } else {
                InvalidateRect(hwnd, null(), 0);
            }
            return 0;
        }
        0x020a => {
            let (x, y) = xy(l);
            let mut point = Point { x, y };
            ScreenToClient(hwnd, &mut point);
            if let Some(id @ 20..=24) = row_at(point.x, point.y, app.tray_scale, app.tray_vbn)
                .filter(|&id| app.tray_item_enabled(id))
            {
                app.tray_wheel += ((w >> 16) as u16 as i16) as i32;
                let steps = app.tray_wheel / 120;
                app.tray_wheel %= 120;
                if steps != 0 {
                    app.tray_volume(id, steps);
                }
            }
            return 0;
        }
        0x0100 if w == 0x1b => {
            app.close_tray_popup();
            return 0;
        }
        0x0010 => {
            if app.tray_popup == hwnd {
                app.close_tray_popup();
            } else {
                DestroyWindow(hwnd);
            }
            return 0;
        }
        0x0002 => {
            if app.tray_popup == hwnd {
                app.tray_popup = 0;
                app.tray_hover = None;
                app.tray_pressed = None;
            }
            return 0;
        }
        _ => {}
    }
    DefWindowProcW(hwnd, msg, w, l)
}
