use crate::{config::Binding, native::*};
#[link(name = "user32")]
extern "system" {
    fn MapVirtualKeyW(code: u32, kind: u32) -> u32;
    fn GetKeyNameTextW(param: i32, buf: *mut u16, size: i32) -> i32;
}
pub fn modifiers() -> u32 {
    let down = |k| unsafe { GetKeyState(k) < 0 };
    (if down(0x10) { 4 } else { 0 })
        | (if down(0x11) { 2 } else { 0 })
        | (if down(0x12) { 1 } else { 0 })
        | (if down(0x5b) || down(0x5c) { 8 } else { 0 })
}
pub fn modifier(k: u32) -> bool {
    matches!(k, 0x10 | 0x11 | 0x12 | 0xa0..=0xa5 | 0x5b | 0x5c)
}
pub fn describe(b: Option<Binding>, lang: usize) -> String {
    let Some(b) = b else {
        return crate::i18n::text(lang, crate::i18n::T::Off).into();
    };
    let mut parts = Vec::new();
    if b.mods & 2 != 0 {
        parts.push("Ctrl".to_string());
    }
    if b.mods & 1 != 0 {
        parts.push("Alt".to_string());
    }
    if b.mods & 4 != 0 {
        parts.push("Shift".to_string());
    }
    if b.mods & 8 != 0 {
        parts.push("Win".to_string());
    }
    let key = match b.key {
        0x30..=0x39 | 0x41..=0x5a => char::from_u32(b.key).unwrap_or('?').to_string(),
        0x70..=0x87 => format!("F{}", b.key - 0x6f),
        _ => unsafe {
            let scan = MapVirtualKeyW(b.key, 0);
            let extended = if matches!(b.key, 0x21..=0x28 | 0x2d | 0x2e | 0x6f | 0x90 | 0x91) {
                1 << 24
            } else {
                0
            };
            let mut buf = [0u16; 64];
            let n = GetKeyNameTextW(((scan << 16) | extended) as i32, buf.as_mut_ptr(), 64);
            if n > 0 {
                String::from_utf16_lossy(&buf[..n as usize])
            } else {
                format!("VK {:02X}", b.key)
            }
        },
    };
    parts.push(key);
    parts.join("+")
}
pub fn unregister(hwnd: H) {
    unsafe {
        for id in 1..=9 {
            UnregisterHotKey(hwnd, id);
        }
    }
}
pub fn register(hwnd: H, bindings: &[Option<Binding>; 9], channels: usize) -> bool {
    unregister(hwnd);
    let mut ok = true;
    for (i, b) in bindings.iter().enumerate() {
        if i >= channels && i != 8 {
            continue;
        }
        if let Some(b) = b {
            if unsafe { RegisterHotKey(hwnd, (i + 1) as i32, b.mods | 0x4000, b.key) } == 0 {
                ok = false;
            }
        }
    }
    ok
}
pub fn unique(b: &[Option<Binding>; 9]) -> bool {
    for i in 0..9 {
        for j in 0..i {
            if b[i].is_some() && b[i] == b[j] {
                return false;
            }
        }
    }
    true
}
