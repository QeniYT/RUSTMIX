use std::collections::HashMap;
use std::ffi::c_void;
use std::ptr::null_mut;
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppProcess {
    pub pid: u32,
    pub parent: u32,
    pub name: String,
}

pub fn running_apps() -> Vec<AppProcess> {
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return Vec::new();
        };
        let mut entry = PROCESSENTRY32W::default();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut result = Vec::new();
        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                let name = String::from_utf16_lossy(
                    &entry.szExeFile[..entry.szExeFile.iter().position(|&x| x == 0).unwrap_or(260)],
                );
                if entry.th32ProcessID > 4
                    && !name.is_empty()
                    && !name.eq_ignore_ascii_case("svchost.exe")
                    && !name.to_ascii_lowercase().starts_with("rustmix")
                {
                    result.push(AppProcess {
                        pid: entry.th32ProcessID,
                        parent: entry.th32ParentProcessID,
                        name,
                    });
                }
                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = windows::Win32::Foundation::CloseHandle(snapshot);
        result.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
        result.dedup_by(|a, b| a.pid == b.pid);
        result
    }
}
pub type H = isize;
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct R {
    pub l: i32,
    pub t: i32,
    pub r: i32,
    pub b: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Default)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}
#[repr(C)]
pub struct MouseTrack {
    pub size: u32,
    pub flags: u32,
    pub hwnd: H,
    pub time: u32,
}
#[repr(C)]
pub struct Msg {
    pub hwnd: H,
    pub msg: u32,
    pub wp: usize,
    pub lp: isize,
    pub time: u32,
    pub pt: Point,
    pub private: u32,
}
#[repr(C)]
pub struct Paint {
    pub dc: H,
    pub erase: i32,
    pub rect: R,
    pub restore: i32,
    pub update: i32,
    pub reserved: [u8; 32],
}
#[repr(C)]
pub struct WClass {
    pub style: u32,
    pub proc: Option<unsafe extern "system" fn(H, u32, usize, isize) -> isize>,
    pub cls_extra: i32,
    pub win_extra: i32,
    pub instance: H,
    pub icon: H,
    pub cursor: H,
    pub brush: H,
    pub menu: *const u16,
    pub name: *const u16,
}
#[link(name = "user32")]
extern "system" {
    pub fn TrackMouseEvent(event: *mut MouseTrack) -> i32;
    pub fn SendMessageW(h: H, m: u32, w: usize, l: isize) -> isize;
    pub fn RegisterClassW(c: *const WClass) -> u16;
    pub fn CreateWindowExW(
        ex: u32,
        cls: *const u16,
        title: *const u16,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        parent: H,
        menu: H,
        instance: H,
        param: *mut c_void,
    ) -> H;
    pub fn DefWindowProcW(h: H, m: u32, w: usize, l: isize) -> isize;
    pub fn ShowWindow(h: H, cmd: i32) -> i32;
    pub fn UpdateWindow(h: H) -> i32;
    pub fn GetMessageW(m: *mut Msg, h: H, a: u32, b: u32) -> i32;
    pub fn TranslateMessage(m: *const Msg) -> i32;
    pub fn DispatchMessageW(m: *const Msg) -> isize;
    pub fn PostQuitMessage(code: i32);
    pub fn GetClientRect(h: H, r: *mut R) -> i32;
    pub fn GetWindowRect(h: H, r: *mut R) -> i32;
    pub fn SetWindowPos(h: H, after: H, x: i32, y: i32, w: i32, hgt: i32, flags: u32) -> i32;
    pub fn AdjustWindowRect(r: *mut R, style: u32, menu: i32) -> i32;
    pub fn BeginPaint(h: H, p: *mut Paint) -> H;
    pub fn EndPaint(h: H, p: *const Paint) -> i32;
    pub fn InvalidateRect(h: H, r: *const R, erase: i32) -> i32;
    pub fn FillRect(dc: H, r: *const R, b: H) -> i32;
    pub fn DrawTextW(dc: H, text: *const u16, count: i32, r: *mut R, format: u32) -> i32;
    pub fn LoadCursorW(inst: H, name: *const u16) -> H;
    pub fn CreateIconFromResourceEx(
        bits: *const u8,
        size: u32,
        icon: i32,
        version: u32,
        w: i32,
        h: i32,
        flags: u32,
    ) -> H;
    pub fn DestroyIcon(h: H) -> i32;
    pub fn DrawIconEx(
        dc: H,
        x: i32,
        y: i32,
        icon: H,
        w: i32,
        h: i32,
        step: u32,
        brush: H,
        flags: u32,
    ) -> i32;
    pub fn SetTimer(h: H, id: usize, ms: u32, cb: usize) -> usize;
    pub fn KillTimer(h: H, id: usize) -> i32;
    pub fn RegisterHotKey(h: H, id: i32, mods: u32, key: u32) -> i32;
    pub fn UnregisterHotKey(h: H, id: i32) -> i32;
    pub fn GetKeyState(key: i32) -> i16;
    pub fn SetCapture(h: H) -> H;
    pub fn ReleaseCapture() -> i32;
    pub fn ScreenToClient(h: H, p: *mut Point) -> i32;
    pub fn GetCursorPos(p: *mut Point) -> i32;
    pub fn SetForegroundWindow(h: H) -> i32;
    pub fn DestroyWindow(h: H) -> i32;
    pub fn MessageBoxW(h: H, text: *const u16, caption: *const u16, style: u32) -> i32;
    pub fn SystemParametersInfoW(action: u32, param: u32, data: *mut c_void, flags: u32) -> i32;
    pub fn SetProcessDPIAware() -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    pub fn GetModuleHandleW(s: *const u16) -> H;
}
#[link(name = "dwmapi")]
extern "system" {
    fn DwmSetWindowAttribute(h: H, attribute: u32, value: *const c_void, size: u32) -> i32;
}
pub fn suppress_dwm_border(h: H) {
    let rendering_disabled = 1_u32;
    let color_none = 0xffff_fffe_u32;
    unsafe {
        DwmSetWindowAttribute(
            h,
            2,
            (&rendering_disabled as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
        DwmSetWindowAttribute(
            h,
            34,
            (&color_none as *const u32).cast(),
            std::mem::size_of::<u32>() as u32,
        );
    }
}
#[link(name = "gdi32")]
extern "system" {
    pub fn CreateCompatibleDC(dc: H) -> H;
    pub fn DeleteDC(dc: H) -> i32;
    pub fn CreateCompatibleBitmap(dc: H, w: i32, h: i32) -> H;
    pub fn SelectObject(dc: H, obj: H) -> H;
    pub fn DeleteObject(o: H) -> i32;
    pub fn CreateSolidBrush(color: u32) -> H;
    pub fn SetTextColor(dc: H, c: u32) -> u32;
    pub fn SetBkMode(dc: H, m: i32) -> i32;
    pub fn CreateFontW(
        height: i32,
        width: i32,
        esc: i32,
        orient: i32,
        weight: i32,
        italic: u32,
        underline: u32,
        strike: u32,
        charset: u32,
        out: u32,
        clip: u32,
        quality: u32,
        pitch: u32,
        face: *const u16,
    ) -> H;
    pub fn AddFontMemResourceEx(
        data: *const c_void,
        size: u32,
        reserved: *mut c_void,
        count: *mut u32,
    ) -> H;
    pub fn RemoveFontMemResourceEx(handle: H) -> i32;
    pub fn BitBlt(
        dst: H,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        src: H,
        sx: i32,
        sy: i32,
        rop: u32,
    ) -> i32;
}
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
#[link(name = "shell32")]
extern "system" {
    fn ShellExecuteW(
        hwnd: H,
        operation: *const u16,
        file: *const u16,
        params: *const u16,
        dir: *const u16,
        show: i32,
    ) -> H;
}
pub fn open_url(url: &str) {
    let operation = wide("open");
    let target = wide(url);
    unsafe {
        ShellExecuteW(
            0,
            operation.as_ptr(),
            target.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            1,
        );
    }
}
pub fn message(hwnd: H, body: &str, title: &str) {
    unsafe {
        MessageBoxW(hwnd, wide(body).as_ptr(), wide(title).as_ptr(), 0x0000_0040);
    }
}
pub fn icon(index: usize) -> H {
    let b: &[u8] = match index.min(4) {
        0 => include_bytes!("../assets/rustmix-1.ico"),
        1 => include_bytes!("../assets/rustmix-2.ico"),
        2 => include_bytes!("../assets/rustmix-3.ico"),
        3 => include_bytes!("../assets/rustmix-4.ico"),
        _ => include_bytes!("../assets/rustmix-5.ico"),
    };
    let count = u16::from_le_bytes([b[4], b[5]]) as usize;
    let i = (0..count).find(|i| b[6 + i * 16] == 64).unwrap_or(0);
    let p = 6 + i * 16;
    let len = u32::from_le_bytes(b[p + 8..p + 12].try_into().unwrap()) as usize;
    let off = u32::from_le_bytes(b[p + 12..p + 16].try_into().unwrap()) as usize;
    unsafe {
        CreateIconFromResourceEx(
            b[off..off + len].as_ptr(),
            len as u32,
            1,
            0x30000,
            64,
            64,
            0,
        )
    }
}
pub fn set_window_icon(hwnd: H, icon: H) {
    unsafe {
        SendMessageW(hwnd, 0x0080, 0, icon);
        SendMessageW(hwnd, 0x0080, 1, icon);
    }
}
pub const fn rgb(r: u8, g: u8, b: u8) -> u32 {
    r as u32 | ((g as u32) << 8) | ((b as u32) << 16)
}
fn shade(c: u32, k: f32) -> u32 {
    let f = |v: u32| ((v as f32 * k).clamp(0., 255.)) as u8;
    rgb(f(c & 255), f((c >> 8) & 255), f((c >> 16) & 255))
}
pub fn blend(a: u32, b: u32, t: f32) -> u32 {
    let c = |shift: u32| {
        (((a >> shift) & 255) as f32 * (1. - t) + ((b >> shift) & 255) as f32 * t).round() as u8
    };
    rgb(c(0), c(8), c(16))
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub bg: u32,
    pub panel: u32,
    pub edge: u32,
    pub hi: u32,
    pub well: u32,
    pub text: u32,
    pub dim: u32,
    pub accent: u32,
    pub green: u32,
    pub red: u32,
}
impl Palette {
    pub fn colors(self) -> [u32; 10] {
        [
            self.bg,
            self.panel,
            self.edge,
            self.hi,
            self.well,
            self.text,
            self.dim,
            self.accent,
            self.green,
            self.red,
        ]
    }
    pub fn from_colors(c: [u32; 10]) -> Self {
        Self {
            bg: c[0],
            panel: c[1],
            edge: c[2],
            hi: c[3],
            well: c[4],
            text: c[5],
            dim: c[6],
            accent: c[7],
            green: c[8],
            red: c[9],
        }
    }
}
pub fn palette(i: usize) -> Palette {
    match i {
        1 => Palette {
            bg: rgb(17, 25, 36),
            panel: rgb(37, 49, 66),
            edge: rgb(15, 22, 32),
            hi: rgb(84, 105, 126),
            well: rgb(15, 23, 33),
            text: rgb(225, 237, 245),
            dim: rgb(149, 173, 191),
            accent: rgb(54, 218, 237),
            green: rgb(75, 218, 139),
            red: rgb(235, 78, 79),
        },
        2 => Palette {
            bg: rgb(27, 30, 23),
            panel: rgb(54, 61, 44),
            edge: rgb(25, 29, 20),
            hi: rgb(100, 111, 77),
            well: rgb(26, 32, 23),
            text: rgb(232, 233, 208),
            dim: rgb(165, 174, 144),
            accent: rgb(226, 173, 71),
            green: rgb(113, 213, 101),
            red: rgb(224, 78, 66),
        },
        3 => Palette {
            bg: rgb(193, 201, 206),
            panel: rgb(194, 203, 210),
            edge: rgb(99, 113, 124),
            hi: rgb(226, 232, 236),
            well: rgb(222, 229, 234),
            text: rgb(28, 38, 46),
            dim: rgb(78, 93, 105),
            accent: rgb(180, 100, 24),
            green: rgb(35, 169, 91),
            red: rgb(194, 53, 55),
        },
        _ => Palette {
            bg: rgb(21, 27, 32),
            panel: rgb(42, 53, 62),
            edge: rgb(15, 21, 26),
            hi: rgb(79, 95, 106),
            well: rgb(17, 25, 31),
            text: rgb(225, 233, 237),
            dim: rgb(147, 164, 176),
            accent: rgb(244, 169, 61),
            green: rgb(66, 205, 109),
            red: rgb(217, 70, 65),
        },
    }
}
#[derive(Clone, Copy, Debug)]
pub struct BoxR {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}
impl BoxR {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(self, x: i32, y: i32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}
pub struct Graphics {
    dc: H,
    bmp: H,
    old: H,
    w: i32,
    h: i32,
    brushes: HashMap<u32, H>,
    fonts: HashMap<(i32, bool, usize), H>,
    font_handles: [H; 2],
    app_icon: H,
    pub scale: f32,
    sx: f32,
    sy: f32,
    pub ox: i32,
    pub oy: i32,
    pub pal: Palette,
    pub lang: usize,
}
impl Graphics {
    #[cfg(test)]
    pub fn snapshot(&mut self, path: &std::path::Path) -> std::io::Result<()> {
        #[link(name = "gdi32")]
        extern "system" {
            fn GetDIBits(
                dc: H,
                bmp: H,
                start: u32,
                lines: u32,
                bits: *mut c_void,
                info: *mut c_void,
                usage: u32,
            ) -> i32;
        }
        #[link(name = "user32")]
        extern "system" {
            fn GetDC(h: H) -> H;
            fn ReleaseDC(h: H, dc: H) -> i32;
        }
        #[repr(C)]
        struct Info {
            size: u32,
            width: i32,
            height: i32,
            planes: u16,
            bits: u16,
            compression: u32,
            image_size: u32,
            x: i32,
            y: i32,
            used: u32,
            important: u32,
            colors: [u32; 3],
        }
        unsafe {
            let screen = GetDC(0);
            let mut info = Info {
                size: 40,
                width: self.w,
                height: -self.h,
                planes: 1,
                bits: 32,
                compression: 0,
                image_size: 0,
                x: 0,
                y: 0,
                used: 0,
                important: 0,
                colors: [0; 3],
            };
            let mut pixels = vec![0u8; (self.w * self.h * 4) as usize];
            SelectObject(self.dc, self.old);
            let n = GetDIBits(
                screen,
                self.bmp,
                0,
                self.h as u32,
                pixels.as_mut_ptr().cast(),
                (&mut info as *mut Info).cast(),
                0,
            );
            SelectObject(self.dc, self.bmp);
            ReleaseDC(0, screen);
            if n == 0 {
                return Err(std::io::Error::last_os_error());
            }
            let mut out = Vec::new();
            out.extend(b"BM");
            out.extend((54 + pixels.len() as u32).to_le_bytes());
            out.extend([0u8; 4]);
            out.extend(54u32.to_le_bytes());
            let header = std::slice::from_raw_parts((&info as *const Info).cast::<u8>(), 40);
            out.extend(header);
            out.extend(pixels);
            std::fs::write(path, out)
        }
    }
    pub fn new() -> Self {
        unsafe {
            let reg = include_bytes!("../assets/JetBrainsMono-Regular.ttf");
            let bold = include_bytes!("../assets/JetBrainsMono-Bold.ttf");
            let mut count = 0;
            let a = AddFontMemResourceEx(
                reg.as_ptr().cast(),
                reg.len() as u32,
                null_mut(),
                &mut count,
            );
            let b = AddFontMemResourceEx(
                bold.as_ptr().cast(),
                bold.len() as u32,
                null_mut(),
                &mut count,
            );
            Self {
                dc: 0,
                bmp: 0,
                old: 0,
                w: 0,
                h: 0,
                brushes: HashMap::new(),
                fonts: HashMap::new(),
                font_handles: [a, b],
                app_icon: icon(0),
                scale: 1.,
                sx: 1.,
                sy: 1.,
                ox: 0,
                oy: 0,
                pal: palette(0),
                lang: 0,
            }
        }
    }
    pub fn resize(&mut self, screen: H, w: i32, h: i32) -> bool {
        unsafe {
            if w == self.w && h == self.h && self.dc != 0 {
                return false;
            }
            if self.dc != 0 {
                SelectObject(self.dc, self.old);
                DeleteObject(self.bmp);
                DeleteDC(self.dc);
            }
            self.dc = CreateCompatibleDC(screen);
            self.bmp = CreateCompatibleBitmap(screen, w.max(1), h.max(1));
            self.old = SelectObject(self.dc, self.bmp);
            self.w = w;
            self.h = h;
            self.sx = (w as f32 / 1000.).max(0.1);
            self.sy = (h as f32 / 860.).max(0.1);
            self.scale = self.sx.min(self.sy);
            self.ox = 0;
            self.oy = 0;
            for (_, f) in self.fonts.drain() {
                DeleteObject(f);
            }
            true
        }
    }
    pub fn coords(&self, x: i32, y: i32) -> (i32, i32) {
        (
            ((x - self.ox) as f32 / self.sx).floor() as i32,
            ((y - self.oy) as f32 / self.sy).floor() as i32,
        )
    }
    pub fn vertical_scale(&self) -> f32 {
        self.sy
    }
    pub fn horizontal_scale(&self) -> f32 {
        self.sx
    }
    // Keep the destination layout at its final scale while the window reveals it.
    pub fn layout(&mut self, wide: bool, target_width: Option<i32>) {
        let logical = if wide { 1500. } else { 1000. };
        let width = target_width.unwrap_or(self.w).max(1);
        self.sx = width as f32 / logical;
        self.sy = (self.h as f32 / 860.).max(0.1);
        self.scale = self.sx.min(self.sy);
        self.ox = (self.w - width) / 2;
        self.oy = 0;
    }
    pub fn logical_x(&self, x: i32) -> f32 {
        (x - self.ox) as f32 / self.sx
    }
    fn rect(&self, b: BoxR) -> R {
        let x = |n: i32| self.ox + (n as f32 * self.sx).round() as i32;
        let y = |n: i32| self.oy + (n as f32 * self.sy).round() as i32;
        R {
            l: x(b.x),
            t: y(b.y),
            r: x(b.x + b.w),
            b: y(b.y + b.h),
        }
    }
    fn brush(&mut self, c: u32) -> H {
        *self
            .brushes
            .entry(c)
            .or_insert_with(|| unsafe { CreateSolidBrush(c) })
    }
    pub fn raw_fill(&mut self, c: u32) {
        let b = self.brush(c);
        let r = R {
            l: 0,
            t: 0,
            r: self.w,
            b: self.h,
        };
        unsafe {
            FillRect(self.dc, &r, b);
        }
    }
    pub fn fill(&mut self, r: BoxR, c: u32) {
        if r.w <= 0 || r.h <= 0 {
            return;
        }
        let rect = self.rect(r);
        let b = self.brush(c);
        unsafe {
            FillRect(self.dc, &rect, b);
        }
    }
    fn rounded_fill(&mut self, r: BoxR, c: u32) {
        if r.w < 9 || r.h < 9 {
            self.fill(r, c);
            return;
        }
        self.fill(BoxR::new(r.x, r.y + 4, r.w, r.h - 8), c);
        for (dy, inset) in [(0, 3), (1, 1), (2, 1), (3, 0)] {
            self.fill(BoxR::new(r.x + inset, r.y + dy, r.w - 2 * inset, 1), c);
            self.fill(
                BoxR::new(r.x + inset, r.y + r.h - 1 - dy, r.w - 2 * inset, 1),
                c,
            );
        }
    }
    pub fn panel(&mut self, r: BoxR, active: bool) {
        let p = self.pal;
        self.rounded_fill(r, p.edge);
        self.rounded_fill(BoxR::new(r.x + 2, r.y + 2, r.w - 4, r.h - 4), p.hi);
        let body = if active {
            blend(p.panel, p.hi, 0.22)
        } else {
            p.panel
        };
        self.fill(BoxR::new(r.x + 3, r.y + 4, r.w - 6, r.h - 7), body);
        for i in 0..8 {
            let top = r.y + 4 + (r.h - 7) * i / 8;
            let bottom = r.y + 4 + (r.h - 7) * (i + 1) / 8;
            let c = if i < 4 {
                blend(body, p.hi, (4 - i) as f32 * 0.035)
            } else {
                blend(body, p.edge, (i - 3) as f32 * 0.035)
            };
            self.fill(BoxR::new(r.x + 3, top, r.w - 6, bottom - top), c);
        }
        self.fill(BoxR::new(r.x + 5, r.y + r.h - 4, r.w - 10, 1), p.edge);
    }
    pub fn button_surface(&mut self, r: BoxR, selected: bool, down: bool) {
        let p = self.pal;
        if selected || down {
            self.rounded_fill(r, p.edge);
            self.rounded_fill(BoxR::new(r.x + 2, r.y + 2, r.w - 4, r.h - 4), p.hi);
            let inset = if p.text & 255 < 80 {
                blend(p.panel, p.edge, 0.18)
            } else {
                blend(p.well, p.panel, 0.42)
            };
            self.fill(BoxR::new(r.x + 3, r.y + 4, r.w - 6, r.h - 7), inset);
            self.fill(BoxR::new(r.x + 6, r.y + r.h - 5, r.w - 12, 2), p.accent);
        } else {
            self.panel(r, false);
            self.fill(BoxR::new(r.x + 5, r.y + 4, r.w - 10, 1), p.hi);
        }
    }
    pub fn channel_surface(&mut self, r: BoxR, pressed: bool) {
        if !pressed {
            self.button_surface(r, false, false);
            return;
        }
        let p = self.pal;
        self.rounded_fill(r, p.edge);
        self.rounded_fill(BoxR::new(r.x + 2, r.y + 2, r.w - 4, r.h - 4), p.well);
        let inset = blend(p.well, p.panel, 0.48);
        self.fill(BoxR::new(r.x + 4, r.y + 5, r.w - 8, r.h - 9), inset);
        self.fill(
            BoxR::new(r.x + 6, r.y + r.h - 4, r.w - 12, 1),
            blend(p.edge, p.hi, 0.45),
        );
    }
    pub fn well(&mut self, r: BoxR) {
        let p = self.pal;
        self.rounded_fill(r, p.hi);
        self.rounded_fill(BoxR::new(r.x + 1, r.y + 2, r.w - 2, r.h - 3), p.edge);
        self.rounded_fill(BoxR::new(r.x + 3, r.y + 4, r.w - 6, r.h - 7), p.well);
    }
    // Keep circular controls round while the surrounding layout fills the window.
    fn round_at(&mut self, x: i32, y: i32, draw: impl FnOnce(&mut Self)) {
        let saved = (self.sx, self.sy, self.ox, self.oy);
        let px = self.ox + (x as f32 * self.sx).round() as i32;
        let py = self.oy + (y as f32 * self.sy).round() as i32;
        self.sx = self.scale;
        self.sy = self.scale;
        self.ox = px - (x as f32 * self.scale).round() as i32;
        self.oy = py - (y as f32 * self.scale).round() as i32;
        draw(self);
        (self.sx, self.sy, self.ox, self.oy) = saved;
    }
    pub fn screw(&mut self, x: i32, y: i32) {
        self.round_at(x, y, |g| g.screw_inner(x, y));
    }
    fn screw_inner(&mut self, x: i32, y: i32) {
        let p = self.pal;
        self.circle(x, y, 5, p.edge);
        self.circle(x, y - 1, 4, p.hi);
        self.circle(x, y, 3, p.panel);
        self.fill(BoxR::new(x - 2, y, 5, 1), p.edge);
    }
    pub fn circle(&mut self, x: i32, y: i32, r: i32, c: u32) {
        for dy in -r..=r {
            let dx = ((r * r - dy * dy) as f32).sqrt().floor() as i32;
            self.fill(BoxR::new(x - dx, y + dy, dx * 2 + 1, 1), c);
        }
    }
    pub fn polygon(&mut self, points: &[(i32, i32)], color: u32) {
        if points.len() < 3 {
            return;
        }
        let min_y = points.iter().map(|point| point.1).min().unwrap_or(0);
        let max_y = points.iter().map(|point| point.1).max().unwrap_or(0);
        for y in min_y..=max_y {
            let scan_y = y as f32 + 0.5;
            let mut intersections = Vec::new();
            for index in 0..points.len() {
                let (x1, y1) = points[index];
                let (x2, y2) = points[(index + 1) % points.len()];
                if (y1 as f32 <= scan_y && y2 as f32 > scan_y)
                    || (y2 as f32 <= scan_y && y1 as f32 > scan_y)
                {
                    let t = (scan_y - y1 as f32) / (y2 - y1) as f32;
                    intersections.push(x1 as f32 + t * (x2 - x1) as f32);
                }
            }
            intersections.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            for pair in intersections.chunks_exact(2) {
                let left = pair[0].ceil() as i32;
                let right = pair[1].floor() as i32;
                if right >= left {
                    self.fill(BoxR::new(left, y, right - left + 1, 1), color);
                }
            }
        }
    }
    pub fn gear(&mut self, x: i32, y: i32, c: u32) {
        self.round_at(x, y, |g| {
            for i in 0..8 {
                let a = (i as f32 * std::f32::consts::TAU / 8.).cos();
                let b = (i as f32 * std::f32::consts::TAU / 8.).sin();
                g.fill(
                    BoxR::new(
                        x + (a * 8.).round() as i32 - 2,
                        y + (b * 8.).round() as i32 - 2,
                        4,
                        4,
                    ),
                    c,
                );
            }
            g.circle(x, y, 7, c);
            g.circle(x, y, 3, g.pal.panel);
        });
    }
    pub fn checkmark(&mut self, x: i32, y: i32) {
        let c = self.pal.green;
        for (dx, dy) in [
            (0, 5),
            (1, 6),
            (2, 7),
            (3, 8),
            (4, 7),
            (5, 6),
            (6, 5),
            (7, 4),
            (8, 3),
            (9, 2),
        ] {
            self.fill(BoxR::new(x + dx, y + dy, 3, 3), c);
        }
    }
    pub fn app_badge(&mut self, x: i32, y: i32, size: i32) {
        self.round_at(x, y, |g| {
            let r = g.rect(BoxR::new(x - size / 2, y - size / 2, size, size));
            if g.app_icon != 0 {
                unsafe {
                    DrawIconEx(g.dc, r.l, r.t, g.app_icon, r.r - r.l, r.b - r.t, 0, 0, 3);
                }
            }
        });
    }
    pub fn red_surface(&mut self, r: BoxR, down: bool) {
        let p = self.pal;
        self.rounded_fill(r, p.edge);
        self.rounded_fill(
            BoxR::new(r.x + 2, r.y + 2, r.w - 4, r.h - 4),
            blend(p.red, p.hi, 0.25),
        );
        self.rounded_fill(
            BoxR::new(r.x + 3, r.y + 4, r.w - 6, r.h - 7),
            shade(p.red, if down { 0.65 } else { 0.78 }),
        );
    }
    pub fn fader_cap(&mut self, r: BoxR, vertical_track: bool) {
        let p = self.pal;
        self.panel(r, true);
        if vertical_track {
            for dy in [5, 8, 14, 17] {
                self.fill(BoxR::new(r.x + 7, r.y + dy, r.w - 14, 1), p.edge);
            }
            self.fill(BoxR::new(r.x + 5, r.y + r.h / 2 - 1, r.w - 10, 3), p.accent);
        } else {
            for dx in [5, 8, 14, 17] {
                self.fill(BoxR::new(r.x + dx, r.y + 6, 1, r.h - 12), p.edge);
            }
            self.fill(BoxR::new(r.x + r.w / 2 - 1, r.y + 4, 3, r.h - 8), p.accent);
        }
    }
    pub fn knob(&mut self, x: i32, y: i32, r: i32, value: f32, min: f32, max: f32) {
        self.round_at(x, y, |g| g.knob_inner(x, y, r, value, min, max, 10));
    }
    pub fn selector_knob(&mut self, x: i32, y: i32, r: i32, value: f32) {
        self.round_at(x, y, |g| {
            let p = g.pal;
            g.circle(x, y + 5, r + 5, p.edge);
            g.circle(x, y + 3, r + 3, p.dim);
            g.knob_inner(x, y, r, value, 0., 3., 3);
            g.circle(x, y + 1, 5, p.edge);
            g.circle(x, y - 1, 4, p.hi);
            g.circle(x, y, 2, p.panel);
        });
    }
    fn knob_inner(&mut self, x: i32, y: i32, r: i32, value: f32, min: f32, max: f32, ticks: i32) {
        let p = self.pal;
        for i in 0..=ticks {
            let a = (135. + 270. * i as f32 / ticks as f32).to_radians();
            let xx = x + (a.cos() * (r + 5) as f32).round() as i32;
            let yy = y + (a.sin() * (r + 5) as f32).round() as i32;
            self.fill(
                BoxR::new(xx - 1, yy - 1, 2, 2),
                if i as f32 / ticks as f32 <= ((value - min) / (max - min)).clamp(0., 1.) {
                    p.accent
                } else {
                    p.dim
                },
            );
        }
        self.circle(x, y + 2, r + 2, p.edge);
        self.circle(x, y, r + 1, p.hi);
        self.circle(x, y, r - 1, p.edge);
        for dy in -(r - 3)..=r - 3 {
            let rr = r - 3;
            let dx = ((rr * rr - dy * dy) as f32).sqrt() as i32;
            let base = shade(p.hi, 0.82 - (dy as f32 / rr.max(1) as f32) * 0.20);
            self.fill(BoxR::new(x - dx, y + dy, dx * 2 + 1, 1), base);
            self.fill(
                BoxR::new(x - dx, y + dy, (dx / 2).max(1), 1),
                blend(base, p.hi, 0.22),
            );
            self.fill(
                BoxR::new(x + dx / 2, y + dy, (dx / 2).max(1), 1),
                blend(base, p.edge, 0.20),
            );
        }
        let a = (135. + 270. * ((value - min) / (max - min)).clamp(0., 1.)).to_radians();
        for n in 2..=(r - 4).max(2) {
            let xx = x + (a.cos() * n as f32).round() as i32;
            let yy = y + (a.sin() * n as f32).round() as i32;
            self.fill(BoxR::new(xx - 1, yy - 1, 2, 2), p.accent);
        }
    }
    fn font(&mut self, size: i32, bold: bool) -> H {
        let px = ((size as f32 * self.scale).round() as i32).max(9);
        let key = (px, bold, self.lang);
        *self.fonts.entry(key).or_insert_with(|| unsafe {
            let face = match self.lang {
                3 => "Microsoft YaHei UI",
                6 => "Yu Gothic UI",
                7 => "Malgun Gothic",
                8 => "Nirmala UI",
                12 => "Microsoft JhengHei UI",
                14 => "Tahoma",
                15 => "Leelawadee UI",
                _ => "JetBrains Mono",
            };
            CreateFontW(
                -px,
                0,
                0,
                0,
                if bold { 700 } else { 400 },
                0,
                0,
                0,
                1,
                0,
                0,
                5,
                0,
                wide(face).as_ptr(),
            )
        })
    }
    pub fn text_width(&mut self, s: &str, size: i32) -> i32 {
        self.text_width_style(s, size, false)
    }
    pub fn text_width_style(&mut self, s: &str, size: i32, bold: bool) -> i32 {
        let f = self.font(size, bold);
        let t = wide(s);
        let mut r = R::default();
        unsafe {
            let old = SelectObject(self.dc, f);
            DrawTextW(
                self.dc,
                t.as_ptr(),
                (t.len() - 1) as i32,
                &mut r,
                0x400 | 0x20 | 0x800,
            );
            SelectObject(self.dc, old);
        }
        (r.r as f32 / self.sx).ceil() as i32
    }
    pub fn text(&mut self, r: BoxR, s: &str, size: i32, bold: bool, center: bool, color: u32) {
        let f = self.font(size, bold);
        let mut rect = self.rect(r);
        let t = wide(s);
        unsafe {
            let old = SelectObject(self.dc, f);
            SetTextColor(self.dc, color);
            SetBkMode(self.dc, 1);
            DrawTextW(
                self.dc,
                t.as_ptr(),
                (t.len() - 1) as i32,
                &mut rect,
                0x20 | 0x4
                    | 0x800
                    | 0x8000
                    | (if center { 1 } else { 0 })
                    | (if self.lang == 14 { 0x0002_0000 } else { 0 }),
            );
            SelectObject(self.dc, old);
        }
    }
    pub fn icon(&mut self, icon: H, r: BoxR) {
        if icon == 0 {
            return;
        }
        let r = self.rect(r);
        unsafe {
            DrawIconEx(self.dc, r.l, r.t, icon, r.r - r.l, r.b - r.t, 0, 0, 3);
        }
    }
    pub fn set_app_icon(&mut self, icon: H) {
        if icon == 0 || icon == self.app_icon {
            return;
        }
        let old = std::mem::replace(&mut self.app_icon, icon);
        if old != 0 {
            unsafe { DestroyIcon(old) };
        }
    }
    pub fn blit(&self, screen: H) {
        unsafe {
            BitBlt(screen, 0, 0, self.w, self.h, self.dc, 0, 0, 0x00cc0020);
        }
    }
    pub fn blit_scaled(&self, screen: H, width: i32, height: i32) {
        #[link(name = "gdi32")]
        extern "system" {
            fn StretchBlt(
                dst: H,
                x: i32,
                y: i32,
                w: i32,
                h: i32,
                src: H,
                sx: i32,
                sy: i32,
                sw: i32,
                sh: i32,
                rop: u32,
            ) -> i32;
        }
        if self.dc != 0 && width > 0 && height > 0 {
            unsafe {
                StretchBlt(
                    screen, 0, 0, width, height, self.dc, 0, 0, self.w, self.h, 0x00cc0020,
                );
            }
        }
    }
    // The destination is drawn once at its final size. During resizing the
    // window shows a solid background, then the finished scene fades in.
    pub fn blit_fade(&mut self, screen: H, client_w: i32, client_h: i32, alpha: u8) {
        #[link(name = "msimg32")]
        extern "system" {
            fn AlphaBlend(
                dst: H,
                x: i32,
                y: i32,
                w: i32,
                h: i32,
                src: H,
                sx: i32,
                sy: i32,
                sw: i32,
                sh: i32,
                blend: u32,
            ) -> i32;
        }
        unsafe {
            let background = self.brush(self.pal.bg);
            let bounds = R {
                l: 0,
                t: 0,
                r: client_w,
                b: client_h,
            };
            FillRect(screen, &bounds, background);
            if alpha > 0 && client_w == self.w && client_h == self.h {
                if alpha == 255 {
                    self.blit(screen);
                } else {
                    AlphaBlend(
                        screen,
                        0,
                        0,
                        self.w,
                        self.h,
                        self.dc,
                        0,
                        0,
                        self.w,
                        self.h,
                        u32::from_le_bytes([0, 0, alpha, 0]),
                    );
                }
            }
        }
    }
}
impl Drop for Graphics {
    fn drop(&mut self) {
        unsafe {
            if self.dc != 0 {
                SelectObject(self.dc, self.old);
                DeleteObject(self.bmp);
                DeleteDC(self.dc);
            }
            for (_, b) in self.brushes.drain() {
                DeleteObject(b);
            }
            for (_, f) in self.fonts.drain() {
                DeleteObject(f);
            }
            for h in self.font_handles {
                if h != 0 {
                    RemoveFontMemResourceEx(h);
                }
            }
            if self.app_icon != 0 {
                DestroyIcon(self.app_icon);
            }
        }
    }
}

#[repr(C)]
struct Notify {
    size: u32,
    hwnd: H,
    id: u32,
    flags: u32,
    callback: u32,
    icon: H,
    tip: [u16; 128],
    state: u32,
    state_mask: u32,
    info: [u16; 256],
    timeout: u32,
    title: [u16; 64],
    info_flags: u32,
    guid: [u8; 16],
    balloon: H,
}
#[link(name = "shell32")]
extern "system" {
    fn Shell_NotifyIconW(message: u32, data: *const Notify) -> i32;
}
pub fn tray(hwnd: H, icon: H, add: bool) -> bool {
    unsafe {
        let mut n: Notify = std::mem::zeroed();
        n.size = std::mem::size_of::<Notify>() as u32;
        n.hwnd = hwnd;
        n.id = 1;
        n.flags = 1 | 2 | 4;
        n.callback = 0x8001;
        n.icon = icon;
        for (a, b) in n.tip.iter_mut().zip("RUST MIX".encode_utf16()) {
            *a = b;
        }
        Shell_NotifyIconW(if add { 0 } else { 2 }, &n) != 0
    }
}
#[link(name = "advapi32")]
extern "system" {
    fn RegCreateKeyExW(
        root: H,
        sub: *const u16,
        res: u32,
        class: *mut u16,
        opts: u32,
        access: u32,
        sec: *mut c_void,
        out: *mut H,
        disp: *mut u32,
    ) -> i32;
    fn RegSetValueExW(
        key: H,
        name: *const u16,
        res: u32,
        kind: u32,
        data: *const u8,
        size: u32,
    ) -> i32;
    fn RegDeleteValueW(key: H, name: *const u16) -> i32;
    fn RegCloseKey(key: H) -> i32;
}
pub fn autostart(on: bool) -> Result<(), String> {
    unsafe {
        let mut key = 0;
        let root = 0x80000001u32 as i32 as isize;
        let res = RegCreateKeyExW(
            root,
            wide("Software\\Microsoft\\Windows\\CurrentVersion\\Run").as_ptr(),
            0,
            null_mut(),
            0,
            2,
            null_mut(),
            &mut key,
            null_mut(),
        );
        if res != 0 {
            return Err(format!("Registry: {res}"));
        }
        let result = if on {
            let exe = std::env::current_exe().map_err(|e| e.to_string())?;
            let val = wide(&format!("\"{}\" --tray", exe.display()));
            RegSetValueExW(
                key,
                wide("RustMix").as_ptr(),
                0,
                1,
                val.as_ptr().cast(),
                (val.len() * 2) as u32,
            )
        } else {
            let r = RegDeleteValueW(key, wide("RustMix").as_ptr());
            if r == 2 {
                0
            } else {
                r
            }
        };
        RegCloseKey(key);
        if result == 0 {
            Ok(())
        } else {
            Err(format!("Registry: {result}"))
        }
    }
}
