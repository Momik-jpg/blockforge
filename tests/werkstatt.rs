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

#[test]
fn simplify_keeps_the_motion_with_far_fewer_keys() {
    let mut m = blockforge::load(Path::new("templates/quadruped.bf")).unwrap();
    animtools::generate(&mut m, "walk", 1.0, 1.0).unwrap();
    animtools::bake(&mut m, Some("walk"), 60.0);
    let before = m.clone();
    let (a, b) = animtools::simplify(&mut m, Some("walk"), 0.25);
    assert!(b * 3 < a, "{a} -> {b}");
    let clip = |m: &blockforge::model::Model| m.animations.iter().find(|x| x.name == "walk").unwrap().clone();
    let (x, y) = (clip(&before), clip(&m));
    for (s, t) in x.tracks.iter().zip(&y.tracks) {
        for i in 0..=60 {
            let time = i as f64 / 60.0;
            let (p, q) = (blockforge::anim::sample(s, time), blockforge::anim::sample(t, time));
            assert!((0..3).all(|c| (p[c] - q[c]).abs() < 0.26), "{} {time}: {p:?} {q:?}", s.bone);
        }
    }
    // tracks with easings stay untouched
    let mut e = blockforge::compile("model t\nbone b pivot 0 0 0\ncube c size 2 2 2 at 0 0 0\nanim a length 2\nkey b rot 0 0 0 0\nkey b rot 1 50 0 0 ease easeInOutSine\nkey b rot 2 0 0 0 ease catmullrom").unwrap();
    assert_eq!(animtools::simplify(&mut e, None, 5.0), (3, 3));
}

#[test]
fn one_shot_clips_return_to_rest_and_death_stays_on_the_floor() {
    let mut m = blockforge::load(Path::new("templates/quadruped.bf")).unwrap();
    for k in ["attack", "roar", "hurt"] {
        if animtools::generate(&mut m, k, 1.0, 1.0).is_err() {
            continue;
        }
        let a = m.animations.iter().find(|a| a.name == k).unwrap();
        for t in &a.tracks {
            for time in [0.0, 1.0] {
                assert!(blockforge::anim::sample(t, time).iter().all(|v| v.abs() < 1e-6), "{k} {} bei {time}", t.bone);
            }
        }
    }
    let m0 = blockforge::compile("model t\nbone root pivot 0 0 0\nbone body parent root pivot 0 8 0\ncube c size 6 6 10 at 0 5 0\nbone head parent body pivot 0 10 -5\ncube h size 4 4 4 at 0 8 -7").unwrap();
    let mut m = m0.clone();
    animtools::generate(&mut m, "death", 1.0, 1.0).unwrap();
    let a = &m.animations[0];
    assert_eq!(a.loop_mode, blockforge::model::LoopMode::Hold);
    let rest = geom::bounds(&m0, &Pose::new()).0[1];
    for i in 0..=24 {
        let y = geom::bounds(&m, &blockforge::anim::pose_at(a, i as f64 / 24.0)).0[1];
        assert!((y - rest).abs() < 0.05, "Bild {i}: {y}");
    }
}

#[test]
fn check_finds_loop_seams_and_single_frame_jumps() {
    let codes = |anim: &str| {
        let m = blockforge::compile(&format!("model t\ntexture 64x64\nbone b pivot 0 0 0\ncube c size 4 4 4 at 0 0 0\n{anim}")).unwrap();
        validate::check(&m).iter().map(|d| d.code).collect::<Vec<_>>()
    };
    assert!(codes("anim a length 1 loop\nkey b rot 0 0 0 0\nkey b rot 1 0 40 0").contains(&"anim-loop"));
    assert!(!codes("anim a length 1 loop\nkey b rot 0 0 0 0\nkey b rot 0.5 0 40 0\nkey b rot 1 0 0 0").contains(&"anim-loop"));
    assert!(codes("anim a length 1\nkey b pos 0 0 0 0\nkey b pos 0.5 0 0 0\nkey b pos 0.5333 0 9 0\nkey b pos 1 0 9 0").contains(&"anim-jump"));
    assert!(!codes("anim a length 1\nkey b pos 0 0 0 0\nkey b pos 0.5 0 9 0 ease step\nkey b pos 1 0 9 0").contains(&"anim-jump"));
}

#[test]
fn bbmodel_keeps_the_glow_layer_and_reads_bezier_curves() {
    let m = demo();
    let mut tex = texture::Texture::new(m.tex_w, m.tex_h);
    material::paint(&m, &mut tex, &[material::parse_rule("*=eye").unwrap()]);
    // near-black texels of a glow layer count as "not glowing" when it is read again
    let lit = tex.emit.iter().zip(tex.rgba.chunks(4)).filter(|(e, p)| **e != 0 && p[..3].iter().any(|c| *c > 8)).count();
    assert!(lit > 0);
    let v = blockforge::export::bbmodel::to_json(&m, &tex).unwrap();
    assert_eq!(v["textures"].as_array().unwrap().len(), 2);
    let back = blockforge::foreign::from_bbmodel(&v).unwrap();
    let t = back.tex.unwrap();
    assert_eq!((t.w, t.h), (tex.w, tex.h));
    assert_eq!(t.emit.iter().filter(|e| **e != 0).count(), lit);

    let m = blockforge::compile("model t\nbone b pivot 0 0 0\ncube c size 2 2 2 at 0 0 0\nanim a length 1\nkey b rot 0 0 0 0\nkey b rot 1 90 0 0").unwrap();
    let mut v = blockforge::export::bbmodel::to_json(&m, &texture::generate(&m)).unwrap();
    let id = v["animations"][0]["animators"].as_object().unwrap().keys().next().unwrap().clone();
    for k in v["animations"][0]["animators"][&id]["keyframes"].as_array_mut().unwrap() {
        k["interpolation"] = serde_json::json!("bezier");
        k["bezier_left_time"] = serde_json::json!([-0.5, -0.5, -0.5]);
        k["bezier_right_time"] = serde_json::json!([0.5, 0.5, 0.5]);
    }
    let back = blockforge::foreign::from_bbmodel(&v).unwrap().model;
    let at = |t: f64| blockforge::anim::sample(&back.animations[0].tracks[0], t)[0];
    assert!((at(0.5) - 45.0).abs() < 0.1 && at(0.15) < 8.0 && at(0.85) > 82.0, "{} {} {}", at(0.15), at(0.5), at(0.85));
}

#[test]
fn keys_after_the_declared_end_do_not_lengthen_a_loop() {
    let mut m = blockforge::compile("model t\nbone b pivot 0 0 0\ncube c size 2 2 2 at 0 0 0").unwrap();
    let v = serde_json::json!({ "animations": { "animation.t.a": { "loop": true, "animation_length": 1.0,
        "bones": { "b": { "rotation": { "0.0": [0, 0, 0], "0.9": [0, 0, 9], "1.1": [0, 0, 11] } } } } } });
    blockforge::import::animations_from_json(&mut m, &v);
    let a = &m.animations[0];
    assert_eq!(a.length, 1.0);
    let last = a.tracks[0].keys.last().unwrap();
    assert!((last.time - 1.0).abs() < 1e-9 && (last.value[2] - 10.0).abs() < 1e-6, "{last:?}");
}

#[test]
fn summary_folds_warnings_per_clip() {
    let m = blockforge::compile("model t\ntexture 64x64\nbone b pivot 0 0 0\ncube c size 4 4 4 at 0 0 0\nanim a length 1 loop\nkey b rot 0 0 0 0\nkey b rot 1 0 40 0\nanim z length 1 loop\nkey b rot 0 0 0 0\nkey b rot 1 0 40 0").unwrap();
    let s = validate::summary(&validate::check(&m));
    assert_eq!(s.iter().filter(|l| l.contains("[anim-loop]")).count(), 2, "{s:#?}");
    assert!(s.iter().any(|l| l.starts_with("z: 1x [anim-loop]")), "{s:#?}");
}
