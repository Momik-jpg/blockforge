//! Tests for the workshop commands (shapes, materials, repack, animation tools, export, voxels).

use std::path::Path;

use blockforge::render::Pose;
use blockforge::{animtools, export::gltf, geom, material, repack, texture, validate, voxel};

fn demo() -> blockforge::model::Model {
    blockforge::load(Path::new("examples/werkstatt_demo.bf")).unwrap()
}

#[test]
fn shapes_expand_and_check_clean() {
    let m = demo();
    let d = validate::check(&m);
    assert!(d.is_empty(), "{d:?}");
    let cubes: usize = m.bones.iter().map(|b| b.cubes.len()).sum();
    assert!(cubes > 20, "Formen sollten in viele Würfel zerfallen, sind {cubes}");
}

#[test]
fn rod_points_from_a_to_b() {
    let m = blockforge::compile("model t\ntexture 64x64\nbone b pivot 0 0 0\n  rod r from 0 0 0 to 0 10 0 thick 1\n").unwrap();
    let (lo, hi) = geom::bounds(&m, &Pose::new());
    assert!((hi[1] - lo[1] - 10.0).abs() < 0.6, "Höhe {} statt 10", hi[1] - lo[1]);
    assert!(hi[0] - lo[0] < 1.5);
}

#[test]
fn glob_and_rules() {
    assert!(material::glob("*fluegel*", "fluegel_r_arm"));
    assert!(material::glob("bein_*", "bein_vr"));
    assert!(!material::glob("bein_*", "kopf"));
    let r = material::parse_rule("kopf@up=horn:#aa8844:2").unwrap();
    assert_eq!(r.bone, "kopf");
    assert_eq!(r.preset, "horn");
    assert!(material::parse_rule("*=gibtsnicht").is_err());
}

#[test]
fn paint_and_repack_keep_texture() {
    let m = demo();
    let mut tex = texture::Texture::new(m.tex_w as u32, m.tex_h as u32);
    let rules = vec![material::parse_rule("*=scales").unwrap(), material::parse_rule("kopf=horn").unwrap()];
    let n = material::paint(&m, &mut tex, &rules);
    assert!(n > 0);
    let packed = repack::repack(&m, &tex, &repack::RepackOpts::default()).unwrap();
    assert!(packed.faces > 0);
    assert!(packed.tex.w.is_power_of_two());
    let opaque = packed.tex.rgba.chunks(4).filter(|p| p[3] > 0).count();
    assert!(opaque > 100, "neu gepackte Textur ist fast leer");
}

#[test]
fn mirror_names() {
    assert_eq!(animtools::mirror_name("bein_vr").as_deref(), Some("bein_vl"));
    assert_eq!(animtools::mirror_name("right_arm").as_deref(), Some("left_arm"));
    assert_eq!(animtools::mirror_name("fluegel_l_hand").as_deref(), Some("fluegel_r_hand"));
    assert_eq!(animtools::mirror_name("kopf"), None);
}

#[test]
fn generated_walk_moves_legs() {
    let mut m = demo();
    animtools::generate(&mut m, "walk", 1.0, 1.0).unwrap();
    let a = m.animations.iter().find(|a| a.name == "walk").expect("walk fehlt");
    let p = blockforge::anim::pose_at(a, 0.25);
    let r = p.get("bein_vr").map(|b| b.rot[0].abs()).unwrap_or(0.0);
    assert!(r > 1.0, "Bein bewegt sich nicht ({r})");
}

#[test]
fn glb_is_valid_container() {
    let m = demo();
    let tex = texture::debug(&m);
    let glb = gltf::to_glb(&m, &tex, 24.0).unwrap();
    assert_eq!(&glb[0..4], b"glTF");
    assert_eq!(u32::from_le_bytes(glb[4..8].try_into().unwrap()), 2);
    assert_eq!(u32::from_le_bytes(glb[8..12].try_into().unwrap()) as usize, glb.len());
    assert_eq!(glb.len() % 4, 0);
}

#[test]
fn greedy_merges_a_solid_block() {
    let mut g = voxel::Grid::new(4, 3, 2, 1.0, [0.0; 3]);
    for f in g.fill.iter_mut() {
        *f = true;
    }
    assert_eq!(voxel::greedy_boxes(&g).len(), 1);
    let (m, _) = voxel::to_model(&g, "block", &|_, _, _, _| [200, 50, 50, 255]);
    assert!(validate::check(&m).iter().all(|d| d.level != validate::Level::Error));
}

#[test]
fn vox_reader_parses_minimal_file() {
    // MagicaVoxel: 2x2x2 model with two voxels and default palette
    let mut size = Vec::new();
    for v in [2u32, 2, 2] {
        size.extend_from_slice(&v.to_le_bytes());
    }
    let mut xyzi = 2u32.to_le_bytes().to_vec();
    xyzi.extend_from_slice(&[0, 0, 0, 1, 1, 1, 1, 2]);
    let chunk = |id: &[u8], body: &[u8]| {
        let mut c = id.to_vec();
        c.extend_from_slice(&(body.len() as u32).to_le_bytes());
        c.extend_from_slice(&0u32.to_le_bytes());
        c.extend_from_slice(body);
        c
    };
    let children = [chunk(b"SIZE", &size), chunk(b"XYZI", &xyzi)].concat();
    let mut f = b"VOX ".to_vec();
    f.extend_from_slice(&150u32.to_le_bytes());
    f.extend_from_slice(b"MAIN");
    f.extend_from_slice(&0u32.to_le_bytes());
    f.extend_from_slice(&(children.len() as u32).to_le_bytes());
    f.extend_from_slice(&children);
    let g = voxel::read_vox(&f, 1.0).unwrap();
    assert_eq!(g.count(), 2);
}
