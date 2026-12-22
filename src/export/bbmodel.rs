//! Blockbench project (`.bbmodel`, format 5.0, GeckoLib plugin format `geckolib_model`).
//! Everything is in Blockbench editor space = blockforge's internal space, so no flips.
//! See docs/formats.md §5. Texture is embedded as a data URL.

use serde_json::{json, Map, Value};

use crate::model::{Animation, Channel, Key, LoopMode, Model, Track, Uv};
use crate::texture::{self, Texture};

/// Deterministic UUID (v4 layout) from a label, so re-exports stay diff-friendly.
fn uuid(label: &str) -> String {
    let mut h: [u64; 2] = [0xcbf2_9ce4_8422_2325, 0x9e37_79b9_7f4a_7c15];
    for (i, b) in label.bytes().enumerate() {
        let k = i % 2;
        h[k] ^= b as u64;
        h[k] = h[k].wrapping_mul(0x0100_0000_01b3);
        h[1 - k] = h[1 - k].rotate_left(5) ^ h[k];
    }
    let x = format!("{:016x}{:016x}", h[0], h[1]);
    format!("{}-{}-4{}-8{}-{}", &x[0..8], &x[8..12], &x[13..16], &x[17..20], &x[20..32])
}

fn n(v: f64) -> Value {
    let v = (v * 1_000_000.0).round() / 1_000_000.0 + 0.0;
    if v.fract() == 0.0 { json!(v as i64) } else { json!(v) }
}

fn v3(v: [f64; 3]) -> Value {
    json!([n(v[0]), n(v[1]), n(v[2])])
}

/// Box-UV face rects [u1, v1, u2, v2] as Blockbench writes them (informative; BB recomputes them).
fn box_faces(u: f64, v: f64, size: [f64; 3]) -> Map<String, Value> {
    let (w, h, d) = (size[0].floor(), size[1].floor(), size[2].floor());
    let mut f = Map::new();
    let mut put = |k: &str, r: [f64; 4]| {
        f.insert(k.into(), json!({ "uv": [n(r[0]), n(r[1]), n(r[2]), n(r[3])], "texture": 0 }));
    };
    put("north", [u + d, v + d, u + d + w, v + d + h]);
    put("east", [u, v + d, u + d, v + d + h]);
    put("south", [u + 2.0 * d + w, v + d, u + 2.0 * d + 2.0 * w, v + d + h]);
    put("west", [u + d + w, v + d, u + 2.0 * d + w, v + d + h]);
    put("up", [u + d + w, v + d, u + d, v]);
    put("down", [u + d + 2.0 * w, v, u + d + w, v + d]);
    f
}

/// Which Blockbench project format is written.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum BbFormat {
    /// GeckoLib plugin format: keeps GeckoLib easings, needs the plugin installed.
    #[default]
    Geckolib,
    /// Bedrock entity: opens in every Blockbench, easings become plain keyframes.
    Bedrock,
}

/// Blockbench rounds key times to `1/snapping` s when it exports an animation (and honours at
/// most 120). Returns the smallest rate every key time falls on, so nothing is moved.
fn snapping(a: &Animation) -> u32 {
    let times: Vec<f64> = a
        .tracks
        .iter()
        .flat_map(|t| t.keys.iter().map(|k| k.time))
        .chain(a.sounds.iter().map(|s| s.0))
        .chain(a.events.iter().map(|e| e.0))
        .collect();
    let off = |fps: u32| times.iter().map(|t| (t - (t * fps as f64).round() / fps as f64).abs()).fold(0.0, f64::max);
    // key times are stored with four decimals
    let exact = |fps: &u32| off(*fps) < 2e-4;
    [20, 24].into_iter().find(exact).or_else(|| (10..=120).find(exact)).unwrap_or(120)
}

/// Replaces every segment Blockbench alone cannot play like GeckoLib (named easings, and
/// catmullrom next to another kind) by linear keys on a 1/24 s grid.
fn plain_keys(t: &Track) -> Track {
    let mut keys: Vec<Key> = Vec::new();
    for (i, k) in t.keys.iter().enumerate() {
        if i > 0 && !matches!(k.ease.as_str(), "linear" | "step") {
            let (a, b) = (t.keys[i - 1].time, k.time);
            let (from, to) = ((a * 24.0).floor() as i64 + 1, (b * 24.0).ceil() as i64);
            for f in from..to {
                let time = f as f64 / 24.0;
                if time > a + 1e-3 && time < b - 1e-3 {
                    keys.push(Key { time, value: crate::anim::sample(t, time), ease: "linear".into(), line: None });
                }
            }
        }
        let ease = if i > 0 && k.ease == "step" { "step" } else { "linear" };
        keys.push(Key { ease: ease.into(), ..k.clone() });
    }
    Track { bone: t.bone.clone(), channel: t.channel, keys }
}

pub fn to_json(m: &Model, tex: &Texture) -> anyhow::Result<Value> {
    to_json_as(m, tex, BbFormat::Geckolib)
}

pub fn to_json_as(m: &Model, tex: &Texture, format: BbFormat) -> anyhow::Result<Value> {
    let plain;
    let m = if format == BbFormat::Bedrock {
        let mut c = m.clone();
        for t in c.animations.iter_mut().flat_map(|a| a.tracks.iter_mut()) {
            *t = plain_keys(t);
        }
        plain = c;
        &plain
    } else {
        m
    };
    let mut elements = Vec::new();
    let mut groups = Vec::new();
    let gid = |b: &str| uuid(&format!("{}/group/{b}", m.name));

    // elements and groups
    let mut cube_ids: Vec<Vec<String>> = Vec::new();
    let mut loc_ids: Vec<Vec<String>> = Vec::new();
    for (bi, b) in m.bones.iter().enumerate() {
        groups.push(json!({
            "uuid": gid(&b.name), "name": b.name,
            "origin": v3(b.pivot), "rotation": v3(b.rotation),
            "color": bi % 8, "export": true, "mirror_uv": false,
            "isOpen": true, "locked": false, "visibility": true, "autouv": 0
        }));
        let mut ids = Vec::new();
        for (ci, c) in b.cubes.iter().enumerate() {
            let id = uuid(&format!("{}/cube/{}/{ci}/{}", m.name, b.name, c.name));
            let center = [c.from[0] + c.size[0] / 2.0, c.from[1] + c.size[1] / 2.0, c.from[2] + c.size[2] / 2.0];
            let to = c.to();
            let mut e = json!({
                "uuid": id, "type": "cube", "name": c.name,
                "rescale": false, "locked": false, "render_order": "default",
                "from": v3(c.from), "to": v3(to),
                "autouv": 0, "color": bi % 8,
                "origin": v3(c.pivot.unwrap_or(center)), "rotation": v3(c.rotation),
                "inflate": n(c.inflate), "mirror_uv": c.mirror
            });
            match &c.uv {
                Uv::Box([u, v]) => {
                    e["box_uv"] = json!(true);
                    e["uv_offset"] = json!([n(*u), n(*v)]);
                    e["faces"] = Value::Object(box_faces(*u, *v, c.size));
                }
                Uv::PerFace(list) => {
                    e["box_uv"] = json!(false);
                    let mut f = Map::new();
                    for name in crate::model::BEDROCK_FACES {
                        let face = match list.iter().find(|x| x.name == name) {
                            Some(x) => {
                                // Bedrock up/down store the far corner + negative size (formats.md §2.3)
                                let r = if name == "up" || name == "down" {
                                    [x.uv[0] + x.size[0], x.uv[1] + x.size[1], x.uv[0], x.uv[1]]
                                } else {
                                    [x.uv[0], x.uv[1], x.uv[0] + x.size[0], x.uv[1] + x.size[1]]
                                };
                                let mut o = json!({ "uv": [n(r[0]), n(r[1]), n(r[2]), n(r[3])], "texture": 0 });
                                if x.rotation != 0 {
                                    o["rotation"] = json!(x.rotation.rem_euclid(360));
                                }
                                o
                            }
                            // a missing face is not drawn in GeckoLib
                            None => json!({ "uv": [0, 0, 0, 0], "texture": null }),
                        };
                        f.insert(name.into(), face);
                    }
                    e["faces"] = Value::Object(f);
                }
                Uv::Auto | Uv::SharedWith(..) => anyhow::bail!("Würfel {}.{} hat keine UV", b.name, c.name),
            }
            elements.push(e);
            ids.push(id);
        }
        cube_ids.push(ids);
        let mut lids = Vec::new();
        for l in &b.locators {
            let id = uuid(&format!("{}/locator/{}/{}", m.name, b.name, l.name));
            elements.push(json!({
                "uuid": id, "type": "locator", "name": l.name,
                "position": v3(l.offset), "rotation": v3(l.rotation.unwrap_or([0.0; 3]))
            }));
            lids.push(id);
        }
        loc_ids.push(lids);
    }

    // outliner tree: cubes and locators first, then child bones
    fn node(m: &Model, bi: usize, cube_ids: &[Vec<String>], loc_ids: &[Vec<String>], gid: &dyn Fn(&str) -> String, depth: usize) -> Value {
        let b = &m.bones[bi];
        let mut children: Vec<Value> = cube_ids[bi].iter().chain(&loc_ids[bi]).map(|s| json!(s)).collect();
        if depth < m.bones.len() {
            for (ci, c) in m.bones.iter().enumerate() {
                if c.parent.as_deref() == Some(&b.name) {
                    children.push(node(m, ci, cube_ids, loc_ids, gid, depth + 1));
                }
            }
        }
        json!({ "uuid": gid(&b.name), "isOpen": true, "children": children })
    }
    let outliner: Vec<Value> = m
        .bones
        .iter()
        .enumerate()
        .filter(|(_, b)| b.parent.as_ref().is_none_or(|p| m.bone(p).is_none()))
        .map(|(bi, _)| node(m, bi, &cube_ids, &loc_ids, &gid, 0))
        .collect();

    // animations
    let mut anims = Vec::new();
    for a in &m.animations {
        let key = a.key(&m.name);
        let mut animators = Map::new();
        for t in &a.tracks {
            let Some(_) = m.bone(&t.bone) else { continue };
            let entry = animators
                .entry(gid(&t.bone))
                .or_insert_with(|| json!({ "name": t.bone, "type": "bone", "keyframes": [] }));
            let ch = match t.channel {
                Channel::Rotation => "rotation",
                Channel::Position => "position",
                Channel::Scale => "scale",
            };
            for (i, k) in t.keys.iter().enumerate() {
                // our easing belongs to the segment *into* the key; Blockbench's step belongs to the
                // key the segment starts at, so a step moves one key back
                let next_is_step = t.keys.get(i + 1).is_some_and(|nk| nk.ease == "step");
                let mut kf = json!({
                    "uuid": uuid(&format!("{key}/{}/{ch}/{i}", t.bone)),
                    "channel": ch, "time": n(k.time), "color": -1,
                    "data_points": [{ "x": n(k.value[0]), "y": n(k.value[1]), "z": n(k.value[2]) }]
                });
                let interpolation = if next_is_step {
                    "step"
                } else if k.ease == "catmullrom" {
                    "catmullrom"
                } else {
                    "linear"
                };
                kf["interpolation"] = json!(interpolation);
                if k.ease.starts_with("ease") && interpolation == "linear" {
                    kf["easing"] = json!(k.ease); // GeckoLib plugin property
                }
                entry["keyframes"].as_array_mut().unwrap().push(kf);
            }
        }
        if !a.sounds.is_empty() || !a.events.is_empty() {
            let mut kfs = Vec::new();
            for (i, (t, id)) in a.sounds.iter().enumerate() {
                kfs.push(json!({ "uuid": uuid(&format!("{key}/sound/{i}")), "channel": "sound", "time": n(*t), "color": -1,
                    "data_points": [{ "effect": id, "file": "" }] }));
            }
            for (i, (t, text)) in a.events.iter().enumerate() {
                kfs.push(json!({ "uuid": uuid(&format!("{key}/timeline/{i}")), "channel": "timeline", "time": n(*t), "color": -1,
                    "data_points": [{ "script": text }] }));
            }
            animators.insert("effects".into(), json!({ "name": "Effects", "type": "effect", "keyframes": kfs }));
        }
        anims.push(json!({
            "uuid": uuid(&format!("{}/anim/{key}", m.name)),
            "name": key,
            "loop": match a.loop_mode { LoopMode::Loop => "loop", LoopMode::Once => "once", LoopMode::Hold => "hold" },
            "override": false, "length": n(a.length), "snapping": snapping(a), "selected": false,
            "anim_time_update": "", "blend_weight": "", "start_delay": "", "loop_delay": "",
            "animators": Value::Object(animators)
        }));
    }

    // the glow layer travels along as a second texture that no face uses
    let mut layers = vec![(m.name.clone(), "texture", texture::encode_png(tex)?)];
    if let Some(g) = crate::scene::glow_layer(tex) {
        layers.push((format!("{}_glowmask", m.name), "glowmask", texture::encode_png(&g)?));
    }
    let textures: Vec<Value> = layers
        .iter()
        .enumerate()
        .map(|(i, (name, id, png))| {
            json!({
                "uuid": uuid(&format!("{}/{id}", m.name)),
                "name": format!("{name}.png"), "folder": "", "namespace": "", "id": i.to_string(),
                "width": tex.w, "height": tex.h, "uv_width": m.tex_w, "uv_height": m.tex_h,
                "particle": false, "use_as_default": i == 0, "render_mode": "default", "render_sides": "auto",
                "source": format!("data:image/png;base64,{}", texture::to_base64(png)),
                "internal": true
            })
        })
        .collect();
    let (mut max_xz, mut max_y) = (0.0f64, 0.0f64);
    for c in m.bones.iter().flat_map(|b| &b.cubes) {
        let to = c.to();
        max_xz = max_xz.max(c.from[0].abs()).max(to[0].abs()).max(c.from[2].abs()).max(to[2].abs());
        max_y = max_y.max(to[1]);
    }
    let vb_w = ((max_xz * 2.0) / 16.0).ceil() + 1.0;
    let vb_h = (max_y / 16.0).ceil() + 1.0;

    Ok(json!({
        "meta": { "format_version": "5.0", "model_format": match format { BbFormat::Geckolib => "geckolib_model", BbFormat::Bedrock => "bedrock" }, "box_uv": true },
        "name": m.name,
        "model_identifier": m.name,
        "visible_box": [n(vb_w), n(vb_h), n(vb_h / 2.0)],
        "resolution": { "width": m.tex_w, "height": m.tex_h },
        "elements": elements,
        "groups": groups,
        "outliner": outliner,
        "textures": textures,
        "animations": anims
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bb(src: &str) -> Value {
        let m = crate::compile(src).unwrap();
        to_json(&m, &texture::generate(&m)).unwrap()
    }

    #[test]
    fn structure_and_tree() {
        let v = bb(include_str!("../../examples/test_mob.bf"));
        assert_eq!(v["meta"]["model_format"], "geckolib_model");
        assert_eq!(v["meta"]["format_version"], "5.0");
        assert_eq!(v["groups"].as_array().unwrap().len(), 6);
        // one root (body) with head, arms and legs inside
        let out = v["outliner"].as_array().unwrap();
        assert_eq!(out.len(), 1);
        let kids = out[0]["children"].as_array().unwrap();
        assert_eq!(kids.iter().filter(|k| k.is_object()).count(), 5);
        assert!(v["textures"][0]["source"].as_str().unwrap().starts_with("data:image/png;base64,iVBOR"));
        // all uuids unique
        let mut ids: Vec<String> = Vec::new();
        for k in ["elements", "groups"] {
            for e in v[k].as_array().unwrap() {
                ids.push(e["uuid"].as_str().unwrap().to_string());
            }
        }
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n);
    }

    #[test]
    fn editor_space_no_flip_and_box_faces_match_blockbench_example() {
        let v = bb("model e\ntexture 64x64\nbone body pivot 0 12 0\ncube body size 8 8 4 from -4 8 -2 uv 0 0");
        let e = &v["elements"][0];
        assert_eq!(e["from"], json!([-4, 8, -2]));
        assert_eq!(e["to"], json!([4, 16, 2]));
        // the example from docs/formats.md §5.7 (w=8, h=8, d=4 at 0,0)
        assert_eq!(e["faces"]["north"]["uv"], json!([4, 4, 12, 12]));
        assert_eq!(e["faces"]["east"]["uv"], json!([0, 4, 4, 12]));
        assert_eq!(e["faces"]["south"]["uv"], json!([16, 4, 24, 12]));
        assert_eq!(e["faces"]["west"]["uv"], json!([12, 4, 16, 12]));
        assert_eq!(e["faces"]["up"]["uv"], json!([12, 4, 4, 0]));
        assert_eq!(e["faces"]["down"]["uv"], json!([20, 0, 12, 4]));
    }

    #[test]
    fn animation_keyframes() {
        let v = bb("model a\nbone b pivot 0 0 0\ncube c size 2 2 2 at 0 0 0\nanim x length 1 loop\nkey b rot 0 0 0 0\nkey b rot 0.5 10 20 30 ease easeInOutSine\nkey b rot 0.75 5 0 0\nkey b rot 1 0 0 0 ease step");
        let a = &v["animations"][0];
        assert_eq!(a["name"], "animation.a.x");
        assert_eq!(a["loop"], "loop");
        let kfs = a["animators"].as_object().unwrap().values().next().unwrap()["keyframes"].as_array().unwrap().clone();
        assert_eq!(kfs[1]["easing"], "easeInOutSine");
        assert_eq!(kfs[1]["data_points"][0]["y"], json!(20)); // editor space, not flipped
        // Blockbench's step sits on the key the jump starts from
        assert_eq!(kfs[2]["interpolation"], "step");
        assert_eq!(kfs[3]["interpolation"], "linear");
    }

    #[test]
    fn snapping_fits_the_key_times() {
        let snap = |t: &str| {
            let v = bb(&format!("model a\nbone b pivot 0 0 0\ncube c size 2 2 2 at 0 0 0\nanim x length 1\nkey b rot 0 0 0 0\nkey b rot {t} 9 0 0"));
            v["animations"][0]["snapping"].as_u64().unwrap()
        };
        assert_eq!(snap("0.55"), 20);
        assert_eq!(snap("0.0417"), 24);
        assert_eq!(snap("0.0333"), 30);
    }

    #[test]
    fn bedrock_format_bakes_easings() {
        let m = crate::compile("model a\nbone b pivot 0 0 0\ncube c size 2 2 2 at 0 0 0\nanim x length 1\nkey b rot 0 0 0 0\nkey b rot 1 90 0 0 ease easeInOutSine").unwrap();
        let v = to_json_as(&m, &texture::generate(&m), BbFormat::Bedrock).unwrap();
        assert_eq!(v["meta"]["model_format"], "bedrock");
        let kfs = v["animations"][0]["animators"].as_object().unwrap().values().next().unwrap()["keyframes"].as_array().unwrap().clone();
        assert_eq!(kfs.len(), 25);
        assert!(kfs.iter().all(|k| k["interpolation"] == "linear" && k.get("easing").is_none()));
        let want = crate::anim::sample(&m.animations[0].tracks[0], 0.25)[0];
        assert!((kfs[6]["data_points"][0]["x"].as_f64().unwrap() - want).abs() < 1e-4);
    }
}
