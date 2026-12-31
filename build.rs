use std::{env, fs, path::PathBuf};
fn word(v: &mut Vec<u8>, n: u16) {
    v.extend(n.to_le_bytes());
}
fn dword(v: &mut Vec<u8>, n: u32) {
    v.extend(n.to_le_bytes());
}
fn resource(v: &mut Vec<u8>, kind: u16, id: u16, data: &[u8]) {
    dword(v, data.len() as u32);
    dword(v, 32);
    word(v, 0xffff);
    word(v, kind);
    word(v, 0xffff);
    word(v, id);
    dword(v, 0);
    word(v, 0x1030);
    word(v, 0x409);
    dword(v, 0);
    dword(v, 0);
    v.extend(data);
    while v.len() % 4 != 0 {
        v.push(0);
    }
}
fn main() {
    println!("cargo:rerun-if-changed=assets/rustmix.ico");
    let ico = fs::read("assets/rustmix.ico").unwrap();
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut res = Vec::new();
    dword(&mut res, 0);
    dword(&mut res, 32);
    word(&mut res, 0xffff);
    word(&mut res, 0);
    word(&mut res, 0xffff);
    word(&mut res, 0);
    dword(&mut res, 0);
    word(&mut res, 0);
    word(&mut res, 0);
    dword(&mut res, 0);
    dword(&mut res, 0);
    let mut group = Vec::new();
    word(&mut group, 0);
    word(&mut group, 1);
    word(&mut group, count as u16);
    for i in 0..count {
        let p = 6 + 16 * i;
        group.extend(&ico[p..p + 12]);
        word(&mut group, (i + 1) as u16);
        let len = u32::from_le_bytes(ico[p + 8..p + 12].try_into().unwrap()) as usize;
        let off = u32::from_le_bytes(ico[p + 12..p + 16].try_into().unwrap()) as usize;
        resource(&mut res, 3, (i + 1) as u16, &ico[off..off + len]);
    }
    resource(&mut res, 14, 1, &group);
    let file = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("rustmix.res");
    fs::write(&file, res).unwrap();
    println!("cargo:rustc-link-arg={}", file.display());
}
