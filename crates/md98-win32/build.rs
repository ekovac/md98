//! Embeds `assets/md98.ico` as a native Win32 `.res` resource (`RT_GROUP_ICON` ID 1)
//! linked directly by `rust-lld` without requiring external `rc.exe` or `windres`.

use std::env;
use std::fs;
use std::path::PathBuf;

const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;

fn write_res_entry(out: &mut Vec<u8>, res_type: u16, res_id: u16, data: &[u8]) {
    // 32-byte Win32 RES header (both type & name are integer ordinals)
    out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // DataSize
    out.extend_from_slice(&32u32.to_le_bytes()); // HeaderSize
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&res_type.to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&res_id.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    out.extend_from_slice(&0x1030u16.to_le_bytes()); // MOVEABLE | PURE | DISCARDABLE
    out.extend_from_slice(&0x0409u16.to_le_bytes()); // LANG_ENGLISH / SUBLANG_ENGLISH_US
    out.extend_from_slice(&0u32.to_le_bytes()); // Version
    out.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    out.extend_from_slice(data);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}

fn compile_ico_to_res(ico: &[u8]) -> Vec<u8> {
    assert!(ico.len() >= 6, "md98.ico too small");
    let reserved = u16::from_le_bytes([ico[0], ico[1]]);
    let ico_type = u16::from_le_bytes([ico[2], ico[3]]);
    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    assert_eq!(reserved, 0, "invalid ICO reserved field");
    assert_eq!(ico_type, 1, "expected ICO type 1");
    assert!(ico.len() >= 6 + count * 16, "truncated ICO directory");

    let mut res = Vec::with_capacity(ico.len() + 256);
    // Standard 32-byte empty RES magic header
    res.extend_from_slice(&0u32.to_le_bytes());
    res.extend_from_slice(&32u32.to_le_bytes());
    res.extend_from_slice(&0xFFFFu16.to_le_bytes());
    res.extend_from_slice(&0u16.to_le_bytes());
    res.extend_from_slice(&0xFFFFu16.to_le_bytes());
    res.extend_from_slice(&0u16.to_le_bytes());
    res.extend_from_slice(&0u32.to_le_bytes());
    res.extend_from_slice(&0u16.to_le_bytes());
    res.extend_from_slice(&0u16.to_le_bytes());
    res.extend_from_slice(&0u32.to_le_bytes());
    res.extend_from_slice(&0u32.to_le_bytes());

    let mut grp = Vec::with_capacity(6 + count * 14);
    grp.extend_from_slice(&0u16.to_le_bytes());
    grp.extend_from_slice(&1u16.to_le_bytes());
    grp.extend_from_slice(&(count as u16).to_le_bytes());

    for i in 0..count {
        let dir = &ico[6 + i * 16..6 + (i + 1) * 16];
        let bytes_in_res = u32::from_le_bytes([dir[8], dir[9], dir[10], dir[11]]) as usize;
        let image_offset = u32::from_le_bytes([dir[12], dir[13], dir[14], dir[15]]) as usize;
        let icon_id = (i + 1) as u16;
        let img = &ico[image_offset..image_offset + bytes_in_res];

        write_res_entry(&mut res, RT_ICON, icon_id, img);

        // GRPICONDIRENTRY: first 12 bytes of ICONDIRENTRY + 2-byte resource ID
        grp.extend_from_slice(&dir[0..12]);
        grp.extend_from_slice(&icon_id.to_le_bytes());
    }

    // Group icon ID 1 becomes the EXE's default Explorer icon and LoadImageA(hinst, 1, ...)
    write_res_entry(&mut res, RT_GROUP_ICON, 1, &grp);
    res
}

fn main() {
    println!("cargo:rerun-if-changed=assets/md98.ico");
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let ico_path = PathBuf::from("assets/md98.ico");
    let ico_bytes = fs::read(&ico_path).expect("failed to read assets/md98.ico");
    let res_bytes = compile_ico_to_res(&ico_bytes);

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let res_path = out_dir.join("md98.res");
    fs::write(&res_path, res_bytes).expect("failed to write md98.res");
    println!("cargo:rustc-link-arg={}", res_path.display());
}
