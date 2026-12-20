//! Hardening: broken or hostile input must give an error, never a crash, a huge allocation or a
//! file access outside the folder the MCP server allows.

use std::path::{Path, PathBuf};
use std::process::Command;

use blockforge::{material, texture, voxel};

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bf_haertung_{name}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn bf() -> Command {
    Command::new(env!("CARGO_BIN_EXE_blockforge"))
}

const MINI: &str = "model mini\ntexture 32x32\nbone body pivot 0 0 0\n  cube c from -2 0 -2 size 4 4 4 uv 0 0\n";

#[test]
fn sandbox_refuses_files_outside_the_root() {
    let root = tmp("root");
    let outside = tmp("draussen");
    std::fs::write(outside.join("x.bf"), MINI).unwrap();
    std::fs::write(root.join("x.bf"), MINI).unwrap();

    // inside: fine
    let ok = bf().args(["check", "x.bf"]).current_dir(&root).env("BLOCKFORGE_ROOT", &root).output().unwrap();
    assert!(ok.status.success(), "{}", String::from_utf8_lossy(&ok.stderr));

    // absolute path and `..` out of the root: refused
    for p in [outside.join("x.bf").to_string_lossy().into_owned(), format!("../{}/x.bf", outside.file_name().unwrap().to_string_lossy())] {
        let o = bf().args(["check", &p]).current_dir(&root).env("BLOCKFORGE_ROOT", &root).output().unwrap();
        let msg = String::from_utf8_lossy(&o.stderr).into_owned() + &String::from_utf8_lossy(&o.stdout);
        assert!(!o.status.success() && msg.contains("ausserhalb"), "{p}: {msg}");
    }

    // writing outside: refused, nothing written
    let target = outside.join("neu.geo.json");
    let o = bf()
        .args(["convert", "x.bf", &target.to_string_lossy()])
        .current_dir(&root)
        .env("BLOCKFORGE_ROOT", &root)
        .output()
        .unwrap();
    assert!(!o.status.success());
    assert!(!target.exists(), "Datei ausserhalb des Ordners wurde geschrieben");

    // without the variable nothing is restricted
    let free = bf().args(["check", &outside.join("x.bf").to_string_lossy()]).output().unwrap();
    assert!(free.status.success());
}

#[cfg(unix)]
#[test]
fn sandbox_follows_symlinks() {
    let root = tmp("sym");
    let outside = tmp("symziel");
    std::fs::write(outside.join("x.bf"), MINI).unwrap();
    std::os::unix::fs::symlink(outside.join("x.bf"), root.join("link.bf")).unwrap();
    let o = bf().args(["check", "link.bf"]).current_dir(&root).env("BLOCKFORGE_ROOT", &root).output().unwrap();
    assert!(!o.status.success(), "Symlink nach draussen wurde gelesen");
}

fn vox(chunks: &[(&[u8], Vec<u8>)]) -> Vec<u8> {
    let mut children = Vec::new();
    for (id, body) in chunks {
        children.extend_from_slice(id);
        children.extend_from_slice(&(body.len() as u32).to_le_bytes());
        children.extend_from_slice(&0u32.to_le_bytes());
        children.extend_from_slice(body);
    }
    let mut f = b"VOX ".to_vec();
    f.extend_from_slice(&150u32.to_le_bytes());
    f.extend_from_slice(b"MAIN");
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&(children.len() as u32).to_le_bytes());
    f.extend_from_slice(&children);
    f
}

fn le(v: &[u32]) -> Vec<u8> {
    v.iter().flat_map(|x| x.to_le_bytes()).collect()
}

#[test]
fn broken_vox_files_are_errors_not_crashes() {
    // XYZI claims a million voxels but holds one
    let mut xyzi = le(&[1_000_000]);
    xyzi.extend_from_slice(&[0, 0, 0, 1]);
    assert!(voxel::read_vox(&vox(&[(b"SIZE", le(&[2, 2, 2])), (b"XYZI", xyzi)]), 1.0).is_err());
    // SIZE too short
    assert!(voxel::read_vox(&vox(&[(b"SIZE", le(&[2]))]), 1.0).is_err());
    // gigantic size
    assert!(voxel::read_vox(&vox(&[(b"SIZE", le(&[100_000, 100_000, 100_000])), (b"XYZI", le(&[0]))]), 1.0).is_err());
    // voxel outside SIZE and a short palette are skipped
    let mut xyzi = le(&[2]);
    xyzi.extend_from_slice(&[0, 9, 0, 1, 1, 1, 1, 2]);
    let g = voxel::read_vox(&vox(&[(b"SIZE", le(&[2, 2, 2])), (b"XYZI", xyzi), (b"RGBA", vec![1, 2, 3])]), 1.0).unwrap();
    assert_eq!(g.count(), 1);
}

#[test]
fn huge_png_header_is_refused_before_allocating() {
    // valid 1x1 PNG, then patch the IHDR size to 60000 x 60000 (and fix its CRC)
    let mut png = blockforge::render::encode_png(&blockforge::render::Image {
        w: 1,
        h: 1,
        rgb: vec![0, 0, 0],
        bone: vec![0],
        alpha: None,
    })
    .unwrap();
    png[16..20].copy_from_slice(&60000u32.to_be_bytes());
    png[20..24].copy_from_slice(&60000u32.to_be_bytes());
    let crc = crc32(&png[12..29]);
    png[29..33].copy_from_slice(&crc.to_be_bytes());
    let e = texture::Texture::from_png(&png).unwrap_err().to_string();
    assert!(e.contains("zu gross"), "{e}");
}

fn crc32(b: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &x in b {
        c ^= x as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 };
        }
    }
    !c
}

#[test]
fn oversized_shapes_are_errors() {
    let src = "model t\ntexture 64x64\nbone b pivot 0 0 0\n  sphere s at 0 0 0 radius 100000 step 0.1\n";
    let e = blockforge::compile(src).unwrap_err().to_string();
    assert!(e.contains("zu viele"), "{e}");
}

#[test]
fn wildcard_paint_keeps_glowing_eyes() {
    let m = blockforge::load(Path::new("examples/werkstatt_demo.bf")).unwrap();
    let mut tex = texture::Texture::new(m.tex_w as u32, m.tex_h as u32);
    // eyes first (glow), then a general rule: the eyes must keep glowing
    material::paint(&m, &mut tex, &[material::parse_rule("*=eye").unwrap()]);
    let glowing = tex.emit.iter().filter(|e| **e != 0).count();
    assert!(glowing > 0);
    material::paint(&m, &mut tex, &[material::parse_rule("*=scales").unwrap()]);
    assert_eq!(tex.emit.iter().filter(|e| **e != 0).count(), glowing, "*=scales hat Glühen übermalt");
    // a rule that names the bone replaces them
    let bone = m.bones[0].name.clone();
    material::paint(&m, &mut tex, &[material::parse_rule(&format!("{bone}=scales")).unwrap()]);
    assert!(tex.emit.iter().filter(|e| **e != 0).count() < glowing);
}
