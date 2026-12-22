//! Other people's model files: Blockbench projects (`.bbmodel`, every format: GeckoLib, Bedrock,
//! Java block/item, free/generic) and Java Edition block/item models (`.json` with `elements`).
//! Both import into the internal model plus texture, so every blockforge command accepts them.
//! Java models can also be written (`blockforge java`), with display settings.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use crate::model::{Bone, Cube, FaceUv, Locator, Model, Uv, Vec3};
use crate::texture::{self, Texture};

pub struct Loaded {
    pub model: Model,
    pub tex: Option<Texture>,
    pub notes: Vec<String>,
}

/// Which loader a file needs, decided by extension and content.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Kind {
    Bf,
    Geo,
    BbModel,
    Java,
}

pub fn kind(path: &Path, text: &str) -> Kind {
    let p = path.to_string_lossy().to_lowercase();
    if p.ends_with(".bbmodel") {
        return Kind::BbModel;
    }
    if !p.ends_with(".json") {
        return Kind::Bf;
    }
    // cheap sniffing, without parsing twice
    let head: String = text.chars().take(4000).collect();
    if head.contains("minecraft:geometry") || head.contains("\"geometry.") || head.contains("\"bones\"") {
        Kind::Geo
    } else if head.contains("\"meta\"") && head.contains("\"elements\"") && head.contains("format_version") {
        Kind::BbModel
    } else if head.contains("\"elements\"") || head.contains("\"parent\"") || head.contains("\"textures\"") {
        Kind::Java
    } else {
        Kind::Geo
    }
}

fn num(v: &Value) -> f64 {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok())).unwrap_or(0.0)
}

fn vec3(v: Option<&Value>) -> Vec3 {
    match v.and_then(|x| x.as_array()) {
        Some(a) if a.len() >= 3 => [num(&a[0]), num(&a[1]), num(&a[2])],
        _ => [0.0; 3],
    }
}

/// Valid, unique identifier: letters, digits, `_`, `-`; starts with a letter or `_`.
fn ident(raw: &str, fallback: &str, taken: &mut Vec<String>) -> String {
    let mut s: String = raw
        .trim()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c.to_ascii_lowercase() } else { '_' })
        .collect();
    if s.is_empty() {
        s = fallback.to_string();
    }
    if !s.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') {
        s = format!("_{s}");
    }
    let base = s.clone();
    let mut i = 2;
    while taken.contains(&s) {
        s = format!("{base}_{i}");
        i += 1;
    }
    taken.push(s.clone());
    s
}

/// Blockbench face rect [u1, v1, u2, v2] -> internal per-face UV (inverse of `export::bbmodel`).
fn face_from_rect(name: &str, r: [f64; 4], rotation: i64) -> FaceUv {
    if name == "up" || name == "down" {
        FaceUv { name: name.into(), uv: [r[2], r[3]], size: [r[0] - r[2], r[1] - r[3]], rotation }
    } else {
        FaceUv { name: name.into(), uv: [r[0], r[1]], size: [r[2] - r[0], r[3] - r[1]], rotation }
    }
}

/// Internal per-face UV -> Blockbench/Java rect [u1, v1, u2, v2].
pub fn rect_from_face(f: &FaceUv) -> [f64; 4] {
    if f.name == "up" || f.name == "down" {
        [f.uv[0] + f.size[0], f.uv[1] + f.size[1], f.uv[0], f.uv[1]]
    } else {
        [f.uv[0], f.uv[1], f.uv[0] + f.size[0], f.uv[1] + f.size[1]]
    }
}

/// Box-UV layout as per-face rects (Blockbench convention).
pub fn box_rects(u: f64, v: f64, size: Vec3, mirror: bool) -> Vec<(&'static str, [f64; 4])> {
    let (w, h, d) = (size[0].floor(), size[1].floor(), size[2].floor());
    let mut east = [u, v + d, u + d, v + d + h];
    let mut west = [u + d + w, v + d, u + 2.0 * d + w, v + d + h];
    let mut north = [u + d, v + d, u + d + w, v + d + h];
    let mut south = [u + 2.0 * d + w, v + d, u + 2.0 * d + 2.0 * w, v + d + h];
    let mut up = [u + d + w, v + d, u + d, v];
    let mut down = [u + d + 2.0 * w, v, u + d + w, v + d];
    if mirror {
        std::mem::swap(&mut east, &mut west);
        for r in [&mut east, &mut west, &mut north, &mut south, &mut up, &mut down] {
            r.swap(0, 2);
        }
    }
    vec![("north", north), ("east", east), ("south", south), ("west", west), ("up", up), ("down", down)]
}

/// Stacks textures vertically at a common texel density. Returns atlas, UV size (w, h) and the
/// v-offset (in UV units) of each input.
fn stack(textures: &[(Texture, f64, f64)]) -> (Texture, f64, f64, Vec<f64>) {
    let k = textures.iter().map(|(t, uw, _)| (t.w as f64 / uw.max(1.0)).max(1.0)).fold(1.0f64, f64::max).round().max(1.0);
    let uv_w = textures.iter().map(|(_, uw, _)| *uw).fold(1.0f64, f64::max);
    let mut offs = Vec::new();
    let mut uv_h = 0.0;
    for (_, _, uh) in textures {
        offs.push(uv_h);
        uv_h += *uh;
    }
    let (w, h) = ((uv_w * k).ceil() as u32, (uv_h * k).ceil().max(1.0) as u32);
    let mut out = Texture::new(w, h);
    for ((t, uw, uh), off) in textures.iter().zip(&offs) {
        let (tw, th) = ((uw * k) as u32, (uh * k) as u32);
        for y in 0..th {
            for x in 0..tw {
                let sx = (x as u64 * t.w as u64 / tw.max(1) as u64) as i64;
                let sy = (y as u64 * t.h as u64 / th.max(1) as u64) as i64;
                let px = t.get(sx, sy);
                out.set(x as i64, (off * k) as i64 + y as i64, px);
            }
        }
    }
    (out, uv_w, uv_h, offs)
}

// ---------------------------------------------------------------- Blockbench .bbmodel

/// Points between two Blockbench keyframes joined by a bezier curve (handles per axis, in
/// seconds and value units), every 1/24 s.
fn bezier_samples(a: &Value, b: &Value) -> Vec<(f64, Vec3)> {
    let (t0, t1) = (num(&a["time"]), num(&b["time"]));
    let gap = t1 - t0;
    let val = |k: &Value, last: bool| {
        let dp = k["data_points"].get(1).filter(|_| last).unwrap_or(&k["data_points"][0]);
        [num(&dp["x"]), num(&dp["y"]), num(&dp["z"])]
    };
    let (v0, v1) = (val(a, true), val(b, false));
    let handle = |k: &Value, name: &str, default: f64| -> Vec3 {
        k.get(name).filter(|x| x.is_array()).map(|x| vec3(Some(x))).unwrap_or([default; 3])
    };
    // only a keyframe that is itself bezier has handles; the other end is straight
    let bez = |k: &Value| k["interpolation"].as_str() == Some("bezier");
    let (rt, rv) = if bez(a) { (handle(a, "bezier_right_time", 0.1), handle(a, "bezier_right_value", 0.0)) } else { ([0.0; 3], [0.0; 3]) };
    let (lt, lv) = if bez(b) { (handle(b, "bezier_left_time", -0.1), handle(b, "bezier_left_value", 0.0)) } else { ([0.0; 3], [0.0; 3]) };
    let cubic = |p: [f64; 4], s: f64| {
        let r = 1.0 - s;
        r * r * r * p[0] + 3.0 * r * r * s * p[1] + 3.0 * r * s * s * p[2] + s * s * s * p[3]
    };
    let mut out = Vec::new();
    // a broken file must not turn into millions of samples
    let n = ((gap * 24.0).ceil() as usize).min(24 * 600);
    for i in 1..n {
        let t = t0 + gap * i as f64 / n as f64;
        let v = [0, 1, 2].map(|c| {
            let time = [t0, t0 + rt[c].clamp(0.0, gap), t1 + lt[c].clamp(-gap, 0.0), t1];
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..40 {
                let mid = (lo + hi) / 2.0;
                if cubic(time, mid) < t { lo = mid } else { hi = mid }
            }
            cubic([v0[c], v0[c] + rv[c], v1[c] + lv[c], v1[c]], (lo + hi) / 2.0)
        });
        out.push((t, v));
    }
    out
}

pub fn from_bbmodel(v: &Value) -> anyhow::Result<Loaded> {
    let mut notes = Vec::new();
    let format = v["meta"]["model_format"].as_str().unwrap_or("free").to_string();
    let default_box = v["meta"]["box_uv"].as_bool().unwrap_or(false);
    let res_w = num(&v["resolution"]["width"]).max(1.0);
    let res_h = num(&v["resolution"]["height"]).max(1.0);
    let mut taken_models = Vec::new();
    let name = ident(v["model_identifier"].as_str().filter(|s| !s.is_empty()).or(v["name"].as_str()).unwrap_or("modell"), "modell", &mut taken_models);

    // textures (embedded data URLs; linked files are reported)
    let mut texs: Vec<(Texture, f64, f64)> = Vec::new();
    let mut glow: Option<Texture> = None;
    let mut slot: Vec<usize> = Vec::new(); // texture index in the file -> index in `texs`
    for (i, t) in v["textures"].as_array().into_iter().flatten().enumerate() {
        let uw = t.get("uv_width").map(num).filter(|x| *x > 0.0).unwrap_or(res_w).clamp(1.0, 16384.0);
        let uh = t.get("uv_height").map(num).filter(|x| *x > 0.0).unwrap_or(res_h).clamp(1.0, 16384.0);
        let src = t["source"].as_str().unwrap_or("");
        let img = match src.split_once("base64,") {
            Some((_, b64)) => texture::from_base64(b64).ok().and_then(|b| Texture::from_png(&b).ok()),
            None => None,
        };
        let is_glow = t["name"].as_str().is_some_and(|n| n.trim_end_matches(".png").ends_with("_glowmask"));
        if is_glow && i > 0 {
            slot.push(0);
            glow = img;
            continue;
        }
        slot.push(texs.len());
        match img {
            Some(img) => texs.push((img, uw, uh)),
            None => {
                notes.push(format!("Textur {i} ({}) ist nicht eingebettet, Platzhalter verwendet", t["name"].as_str().unwrap_or("?")));
                texs.push((Texture::new(uw as u32, uh as u32), uw, uh));
            }
        }
    }
    let (mut atlas, tex_w, tex_h, offs) = if texs.is_empty() {
        (None, res_w, res_h, vec![0.0])
    } else if texs.len() == 1 {
        let (t, uw, uh) = texs.remove(0);
        (Some(t), uw, uh, vec![0.0])
    } else {
        notes.push(format!("{} Texturen untereinander zu einer zusammengelegt", texs.len()));
        let total: f64 = texs.iter().map(|t| t.2).sum();
        anyhow::ensure!(total <= 16384.0, "Texturen zusammen {total} px hoch: zu gross zum Zusammenlegen");
        let (a, w, h, o) = stack(&texs);
        (Some(a), w, h, o)
    };
    if let (Some(a), Some(g)) = (atlas.as_mut(), &glow) {
        // with several stacked textures the layer belongs to the first one only
        if offs.len() == 1 {
            crate::scene::apply_glow(a, g);
        } else {
            notes.push("Glowmask bei mehreren Texturen nicht übernommen".into());
        }
    }
    let offs: Vec<f64> = if slot.is_empty() { offs } else { slot.iter().map(|s| offs.get(*s).copied().unwrap_or(0.0)).collect() };

    // groups (new format: "groups" array; old format: inside the outliner)
    let mut group_info: HashMap<String, (String, Vec3, Vec3)> = HashMap::new();
    for g in v["groups"].as_array().into_iter().flatten() {
        if let Some(id) = g["uuid"].as_str() {
            group_info.insert(id.into(), (g["name"].as_str().unwrap_or("bone").into(), vec3(g.get("origin")), vec3(g.get("rotation"))));
        }
    }
    let elements: Vec<&Value> = v["elements"].as_array().map(|a| a.iter().collect()).unwrap_or_default();
    let by_id: HashMap<&str, &Value> = elements.iter().filter_map(|e| e["uuid"].as_str().map(|id| (id, *e))).collect();

    let mut bones: Vec<Bone> = Vec::new();
    let mut bone_names: Vec<String> = Vec::new();
    let mut group_bone: HashMap<String, String> = HashMap::new();
    let mut placed: Vec<String> = Vec::new();
    let mut cube_names: Vec<String> = Vec::new();

    struct Ctx<'a> {
        notes: &'a mut Vec<String>,
        default_box: bool,
        offs: &'a [f64],
        cube_names: &'a mut Vec<String>,
        meshes: usize,
    }
    fn element(e: &Value, b: &mut Bone, cx: &mut Ctx) {
        let ty = e["type"].as_str().unwrap_or("cube");
        match ty {
            "cube" => {}
            "locator" | "null_object" => {
                let mut t = Vec::new();
                b.locators.push(Locator {
                    name: ident(e["name"].as_str().unwrap_or("locator"), "locator", &mut t),
                    offset: vec3(e.get("position").or(e.get("from"))),
                    rotation: e.get("rotation").map(|r| vec3(Some(r))),
                });
                return;
            }
            "mesh" => {
                cx.meshes += 1;
                return;
            }
            _ => return,
        }
        if e["export"].as_bool() == Some(false) {
            return;
        }
        let (a, z) = (vec3(e.get("from")), vec3(e.get("to")));
        let from = [a[0].min(z[0]), a[1].min(z[1]), a[2].min(z[2])];
        let size = [(z[0] - a[0]).abs(), (z[1] - a[1]).abs(), (z[2] - a[2]).abs()];
        let boxed = e["box_uv"].as_bool().unwrap_or(cx.default_box);
        let faces = e["faces"].as_object();
        let tex_of = |f: &Value| f["texture"].as_u64().map(|i| i as usize);
        let uv = if boxed {
            let o = e.get("uv_offset").and_then(|x| x.as_array()).map(|a| [num(&a[0]), num(&a[1])]).unwrap_or([0.0, 0.0]);
            let ti = faces.and_then(|f| f.values().find_map(tex_of)).unwrap_or(0);
            Uv::Box([o[0], o[1] + cx.offs.get(ti).copied().unwrap_or(0.0)])
        } else {
            let mut list = Vec::new();
            for name in crate::model::BEDROCK_FACES {
                let Some(f) = faces.and_then(|f| f.get(name)) else { continue };
                if f["texture"].is_null() {
                    continue;
                }
                let Some(r) = f["uv"].as_array().filter(|r| r.len() == 4) else { continue };
                let off = cx.offs.get(tex_of(f).unwrap_or(0)).copied().unwrap_or(0.0);
                let rect = [num(&r[0]), num(&r[1]) + off, num(&r[2]), num(&r[3]) + off];
                list.push(face_from_rect(name, rect, f["rotation"].as_i64().unwrap_or(0)));
            }
            Uv::PerFace(list)
        };
        let raw_name = e["name"].as_str().unwrap_or("cube");
        let cname = ident(raw_name, "cube", cx.cube_names);
        let rotation = vec3(e.get("rotation"));
        let origin = e.get("origin").map(|o| vec3(Some(o)));
        if e.get("rescale").and_then(|r| r.as_bool()) == Some(true) {
            cx.notes.push(format!("Würfel {raw_name}: «rescale» wird ignoriert"));
        }
        b.cubes.push(Cube {
            name: cname,
            from,
            size,
            pivot: origin,
            rotation,
            inflate: e.get("inflate").map(num).unwrap_or(0.0),
            mirror: boxed && e["mirror_uv"].as_bool().unwrap_or(false),
            uv,
            line: None,
        });
    }

    let mut cx = Ctx { notes: &mut notes, default_box, offs: &offs, cube_names: &mut cube_names, meshes: 0 };

    // walk the outliner: strings are elements, objects are groups
    #[allow(clippy::too_many_arguments)]
    fn walk(
        node: &Value,
        parent: Option<&str>,
        group_info: &HashMap<String, (String, Vec3, Vec3)>,
        by_id: &HashMap<&str, &Value>,
        bones: &mut Vec<Bone>,
        bone_names: &mut Vec<String>,
        group_bone: &mut HashMap<String, String>,
        placed: &mut Vec<String>,
        cx: &mut Ctx,
    ) {
        let Some(o) = node.as_object() else { return };
        let id = o.get("uuid").and_then(|x| x.as_str()).unwrap_or("").to_string();
        let (raw, pivot, rot) = group_info.get(&id).cloned().unwrap_or_else(|| {
            (o.get("name").and_then(|x| x.as_str()).unwrap_or("bone").into(), vec3(o.get("origin")), vec3(o.get("rotation")))
        });
        if o.get("export").and_then(|x| x.as_bool()) == Some(false) {
            return;
        }
        let name = ident(&raw, "bone", bone_names);
        group_bone.insert(id, name.clone());
        let bi = bones.len();
        bones.push(Bone { name: name.clone(), parent: parent.map(String::from), pivot, rotation: rot, cubes: Vec::new(), locators: Vec::new(), line: None });
        let mut child_groups = Vec::new();
        for c in o.get("children").and_then(|c| c.as_array()).into_iter().flatten() {
            match c {
                Value::String(eid) => {
                    if let Some(e) = by_id.get(eid.as_str()) {
                        element(e, &mut bones[bi], cx);
                        placed.push(eid.clone());
                    }
                }
                Value::Object(_) => child_groups.push(c),
                _ => {}
            }
        }
        for c in child_groups {
            walk(c, Some(&name), group_info, by_id, bones, bone_names, group_bone, placed, cx);
        }
    }

    let mut loose = Vec::new();
    for node in v["outliner"].as_array().into_iter().flatten() {
        match node {
            Value::String(eid) => loose.push(eid.clone()),
            other => walk(other, None, &group_info, &by_id, &mut bones, &mut bone_names, &mut group_bone, &mut placed, &mut cx),
        }
    }
    // elements outside any group (or no outliner at all) go into a root bone
    let rest: Vec<&Value> = elements
        .iter()
        .filter(|e| e["uuid"].as_str().is_none_or(|id| !placed.contains(&id.to_string())))
        .copied()
        .collect();
    if !rest.is_empty() {
        let name = ident("root", "root", &mut bone_names);
        let mut b = Bone { name, parent: None, pivot: [0.0; 3], rotation: [0.0; 3], cubes: Vec::new(), locators: Vec::new(), line: None };
        for e in rest {
            element(e, &mut b, &mut cx);
        }
        bones.push(b);
    }
    let meshes = cx.meshes;
    drop(cx);
    if meshes > 0 {
        notes.push(format!("{meshes} Mesh(es) übersprungen: GeckoLib/Minecraft zeichnen nur Würfel"));
    }

    let mut model = Model {
        name: name.clone(),
        tex_w: tex_w.round() as u32,
        tex_h: tex_h.round() as u32,
        bones,
        has_mesh: false,
        animations: Vec::new(),
        look: Default::default(),
    };

    // animations: rebuild the Bedrock .animation.json shape and reuse its reader
    let mut anims = Map::new();
    for a in v["animations"].as_array().into_iter().flatten() {
        let aname = a["name"].as_str().unwrap_or("animation").to_string();
        let mut bones_j = Map::new();
        let mut sounds = Map::new();
        let mut events = Map::new();
        for (aid, an) in a["animators"].as_object().into_iter().flatten() {
            if an["type"].as_str() == Some("effect") {
                for k in an["keyframes"].as_array().into_iter().flatten() {
                    let t = format!("{}", num(&k["time"]));
                    let dp = &k["data_points"][0];
                    match k["channel"].as_str() {
                        Some("sound") => {
                            sounds.insert(t, json!({ "effect": dp["effect"].as_str().unwrap_or("") }));
                        }
                        Some("timeline") => {
                            events.insert(t, json!(dp["script"].as_str().unwrap_or("")));
                        }
                        _ => {}
                    }
                }
                continue;
            }
            let bone = group_bone.get(aid).cloned().or_else(|| {
                let n = an["name"].as_str()?;
                model.bones.iter().find(|b| b.name == n.to_lowercase()).map(|b| b.name.clone())
            });
            let Some(bone) = bone else { continue };
            let mut per: HashMap<String, Vec<&Value>> = HashMap::new();
            for k in an["keyframes"].as_array().into_iter().flatten() {
                per.entry(k["channel"].as_str().unwrap_or("rotation").to_string()).or_default().push(k);
            }
            let mut chans = Map::new();
            for (ch, mut keys) in per {
                if !["rotation", "position", "scale"].contains(&ch.as_str()) {
                    continue;
                }
                keys.sort_by(|a, b| num(&a["time"]).total_cmp(&num(&b["time"])));
                let flip = |raw: Vec3| match ch.as_str() {
                    "rotation" => [-raw[0] + 0.0, -raw[1] + 0.0, raw[2]],
                    "position" => [-raw[0] + 0.0, raw[1], raw[2]],
                    _ => raw,
                };
                let interp = |k: &Value| k["interpolation"].as_str().unwrap_or("linear").to_string();
                let mut out = Map::new();
                for (i, k) in keys.iter().enumerate() {
                    if i > 0 && interp(keys[i - 1]) != "step" && (interp(keys[i - 1]) == "bezier" || interp(k) == "bezier") {
                        for (t, v) in bezier_samples(keys[i - 1], k) {
                            out.insert(format!("{t:.4}"), json!({ "vector": flip(v), "lerp_mode": "linear" }));
                        }
                    }
                    let dp = &k["data_points"][0];
                    let raw = [num(&dp["x"]), num(&dp["y"]), num(&dp["z"])];
                    let molang = ["x", "y", "z"].iter().any(|c| dp[*c].as_str().is_some_and(|s| s.trim().parse::<f64>().is_err() && !s.trim().is_empty()));
                    if molang {
                        notes.push(format!("{aname}: {bone} {ch} enthält Molang, als 0 übernommen"));
                    }
                    // internal (= Blockbench) -> file space, the reader flips back
                    let fv = flip(raw);
                    let prev_step = i > 0 && keys[i - 1]["interpolation"].as_str() == Some("step");
                    let ease = if prev_step {
                        "step".to_string()
                    } else if interp(k) == "bezier" || (i > 0 && interp(keys[i - 1]) == "bezier") {
                        "linear".into()
                    } else if interp(k) == "catmullrom" || (i > 0 && interp(keys[i - 1]) == "catmullrom") {
                        "catmullrom".into()
                    } else {
                        k["easing"].as_str().unwrap_or("linear").to_string()
                    };
                    let time = num(&k["time"]);
                    out.insert(format!("{time}"), json!({ "vector": fv, "lerp_mode": ease }));
                    // a second data point is a jump: the value right after this moment
                    if let Some(post) = k["data_points"].get(1) {
                        let v = [num(&post["x"]), num(&post["y"]), num(&post["z"])];
                        if v != raw {
                            out.insert(format!("{:.4}", time + 0.0001), json!({ "vector": flip(v), "lerp_mode": "linear" }));
                        }
                    }
                }
                chans.insert(ch, Value::Object(out));
            }
            bones_j.insert(bone, Value::Object(chans));
        }
        let lp = match a["loop"].as_str() {
            Some("loop") => json!(true),
            Some("hold") => json!("hold_on_last_frame"),
            _ => json!(false),
        };
        let mut aj = json!({ "loop": lp, "animation_length": num(&a["length"]), "bones": bones_j });
        if !sounds.is_empty() {
            aj["sound_effects"] = Value::Object(sounds);
        }
        if !events.is_empty() {
            aj["timeline"] = Value::Object(events);
        }
        anims.insert(aname, aj);
    }
    if !anims.is_empty() {
        notes.extend(crate::import::animations_from_json(&mut model, &json!({ "animations": anims })));
    }
    if format.contains("java") || format == "free" {
        notes.push(format!("Blockbench-Format «{format}» übernommen (Würfel, Bones, UV)"));
    }
    Ok(Loaded { model, tex: atlas, notes })
}

// ---------------------------------------------------------------- Java block / item models

/// `ns:path` -> (ns, path)
fn split_id(id: &str) -> (&str, &str) {
    match id.split_once(':') {
        Some((n, p)) => (n, p),
        None => ("minecraft", id),
    }
}

/// The `assets` folder that contains `path` (…/assets/<ns>/models/…), if any.
fn assets_root(path: &Path) -> Option<PathBuf> {
    let abs = std::path::absolute(path).ok()?;
    let mut cur = abs.parent();
    while let Some(p) = cur {
        if p.file_name().is_some_and(|n| n == "assets") {
            return Some(p.to_path_buf());
        }
        cur = p.parent();
    }
    None
}

/// Reads a Java model and its parents (elements from the nearest model that has them,
/// textures merged child-over-parent).
fn java_chain(path: &Path, notes: &mut Vec<String>) -> anyhow::Result<(Vec<Value>, Map<String, Value>, Option<Value>)> {
    let root = assets_root(path);
    let mut textures = Map::new();
    let mut elements: Option<Vec<Value>> = None;
    let mut display: Option<Value> = None;
    let mut cur = Some(path.to_path_buf());
    let mut depth = 0;
    while let Some(p) = cur.take() {
        depth += 1;
        if depth > 16 {
            break;
        }
        let v: Value = serde_json::from_str(&crate::sandbox::read_string(&p)?)?;
        for (k, t) in v["textures"].as_object().into_iter().flatten() {
            textures.entry(k.clone()).or_insert(t.clone());
        }
        if elements.is_none() {
            elements = v["elements"].as_array().cloned();
        }
        if display.is_none() {
            display = v.get("display").cloned();
        }
        if let Some(parent) = v["parent"].as_str() {
            if parent.starts_with("builtin/") {
                notes.push(format!("Eltern-Modell {parent} ist eingebaut (kein Würfelmodell)"));
                break;
            }
            let (ns, rel) = split_id(parent);
            let cand = root.as_ref().map(|r| r.join(ns).join("models").join(format!("{rel}.json")));
            match cand.filter(|c| c.is_file()) {
                Some(c) => cur = Some(c),
                None if elements.is_none() => notes.push(format!("Eltern-Modell {parent} nicht gefunden (liegt es im assets-Ordner?)")),
                None => {}
            }
        }
    }
    Ok((elements.unwrap_or_default(), textures, display))
}

/// Minecraft's automatic UV for a face without `uv` (in 0..16 block space).
fn java_auto_uv(face: &str, f: Vec3, t: Vec3) -> [f64; 4] {
    match face {
        "down" => [f[0], 16.0 - t[2], t[0], 16.0 - f[2]],
        "up" => [f[0], f[2], t[0], t[2]],
        "north" => [16.0 - t[0], 16.0 - t[1], 16.0 - f[0], 16.0 - f[1]],
        "south" => [f[0], 16.0 - t[1], t[0], 16.0 - f[1]],
        "west" => [f[2], 16.0 - t[1], t[2], 16.0 - f[1]],
        _ => [16.0 - t[2], 16.0 - t[1], 16.0 - f[2], 16.0 - f[1]],
    }
}

pub fn from_java(path: &Path) -> anyhow::Result<Loaded> {
    let mut notes = Vec::new();
    let (elements, textures, _display) = java_chain(path, &mut notes)?;
    if elements.is_empty() {
        anyhow::bail!("{}: keine Würfel (elements) gefunden, auch nicht in den Eltern-Modellen", path.display());
    }
    // resolve #references
    let resolve = |key: &str| -> Option<String> {
        let mut k = key.trim_start_matches('#').to_string();
        for _ in 0..8 {
            match textures.get(&k).and_then(|x| x.as_str()) {
                Some(s) if s.starts_with('#') => k = s.trim_start_matches('#').to_string(),
                Some(s) => return Some(s.to_string()),
                None => return None,
            }
        }
        None
    };
    let root = assets_root(path);
    // collect used textures in order of first use
    let mut used: Vec<String> = Vec::new();
    for e in &elements {
        for f in e["faces"].as_object().into_iter().flatten().map(|(_, f)| f) {
            if let Some(id) = f["texture"].as_str().and_then(|t| resolve(t))
                && !used.contains(&id)
            {
                used.push(id);
            }
        }
    }
    let mut texs: Vec<(Texture, f64, f64)> = Vec::new();
    for id in &used {
        let (ns, rel) = split_id(id);
        let file = root.as_ref().map(|r| r.join(ns).join("textures").join(format!("{rel}.png")));
        let file = file.filter(|f| f.is_file()).or_else(|| {
            let local = path.parent()?.join(format!("{}.png", rel.rsplit('/').next().unwrap_or(rel)));
            local.is_file().then_some(local)
        });
        let t = match file {
            Some(f) => Texture::load_png(&f)?,
            None => {
                notes.push(format!("Textur {id} nicht gefunden, Platzhalter"));
                let mut t = Texture::new(16, 16);
                for y in 0..16 {
                    for x in 0..16 {
                        let c = if (x / 8 + y / 8) % 2 == 0 { [248, 0, 248, 255] } else { [0, 0, 0, 255] };
                        t.set(x, y, c);
                    }
                }
                t
            }
        };
        // animated strips (height = n * width): first frame
        let (tw, th) = (t.w as f64, if t.h > t.w && t.h % t.w == 0 { t.w as f64 } else { t.h as f64 });
        texs.push((t, tw, th));
    }
    if texs.is_empty() {
        texs.push((Texture::new(16, 16), 16.0, 16.0));
    }
    // every texture spans 16 UV units in Java; the atlas keeps each one 16 x 16*h/w units
    let units: Vec<(Texture, f64, f64)> = texs.iter().map(|(t, w, h)| (t.clone(), 16.0, 16.0 * h / w)).collect();
    let (atlas, tex_w, tex_h, offs) = stack(&units);
    let mut cubes = Vec::new();
    let mut names = Vec::new();
    for (i, e) in elements.iter().enumerate() {
        let f = vec3(e.get("from"));
        let t = vec3(e.get("to"));
        let mut list = Vec::new();
        for (fname, fv) in e["faces"].as_object().into_iter().flatten() {
            let Some(tid) = fv["texture"].as_str().and_then(|k| resolve(k)) else { continue };
            let ti = used.iter().position(|u| *u == tid).unwrap_or(0);
            let r = match fv["uv"].as_array().filter(|a| a.len() == 4) {
                Some(a) => [num(&a[0]), num(&a[1]), num(&a[2]), num(&a[3])],
                None => java_auto_uv(fname, f, t),
            };
            let sy = units[ti].2 / 16.0; // non-square textures stretch v
            let rect = [r[0], r[1] * sy + offs[ti], r[2], r[3] * sy + offs[ti]];
            list.push(face_from_rect(fname, rect, fv["rotation"].as_i64().unwrap_or(0)));
        }
        let mut rotation = [0.0; 3];
        let mut pivot = None;
        if let Some(r) = e.get("rotation").filter(|r| r.is_object()) {
            let ax = match r["axis"].as_str().unwrap_or("y") {
                "x" => 0,
                "z" => 2,
                _ => 1,
            };
            rotation[ax] = num(&r["angle"]);
            let o = vec3(r.get("origin"));
            pivot = Some([o[0] - 8.0, o[1], o[2] - 8.0]);
            if r["rescale"].as_bool() == Some(true) {
                notes.push(format!("Würfel {i}: «rescale» wird ignoriert"));
            }
        }
        // block space 0..16 -> centred entity space (x and z shifted by -8)
        cubes.push(Cube {
            name: ident(e["name"].as_str().unwrap_or(&format!("cube{i}")), "cube", &mut names),
            from: [f[0].min(t[0]) - 8.0, f[1].min(t[1]), f[2].min(t[2]) - 8.0],
            size: [(t[0] - f[0]).abs(), (t[1] - f[1]).abs(), (t[2] - f[2]).abs()],
            pivot,
            rotation,
            inflate: 0.0,
            mirror: false,
            uv: Uv::PerFace(list),
            line: None,
        });
    }
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("modell");
    let mut taken = Vec::new();
    let model = Model {
        name: ident(stem, "modell", &mut taken),
        tex_w: tex_w.round() as u32,
        tex_h: tex_h.round() as u32,
        bones: vec![Bone { name: "root".into(), parent: None, pivot: [0.0; 3], rotation: [0.0; 3], cubes, locators: Vec::new(), line: None }],
        has_mesh: false,
        animations: Vec::new(),
        look: Default::default(),
    };
    Ok(Loaded { model, tex: Some(atlas), notes })
}

/// Vanilla `block/block.json` display settings (how a block sits in hand, GUI, on the ground).
pub fn default_display(item: bool) -> Value {
    if item {
        json!({
            "ground": { "rotation": [0, 0, 0], "translation": [0, 2, 0], "scale": [0.5, 0.5, 0.5] },
            "head": { "rotation": [0, 180, 0], "translation": [0, 13, 7], "scale": [1, 1, 1] },
            "thirdperson_righthand": { "rotation": [0, 0, 0], "translation": [0, 3, 1], "scale": [0.55, 0.55, 0.55] },
            "firstperson_righthand": { "rotation": [0, -90, 25], "translation": [1.13, 3.2, 1.13], "scale": [0.68, 0.68, 0.68] },
            "fixed": { "rotation": [0, 180, 0], "scale": [1, 1, 1] }
        })
    } else {
        json!({
            "gui": { "rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.625, 0.625, 0.625] },
            "ground": { "rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.25, 0.25, 0.25] },
            "fixed": { "rotation": [0, 0, 0], "translation": [0, 0, 0], "scale": [0.5, 0.5, 0.5] },
            "thirdperson_righthand": { "rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375] },
            "firstperson_righthand": { "rotation": [0, 45, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4] },
            "firstperson_lefthand": { "rotation": [0, 225, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4] }
        })
    }
}

fn axis_name(a: usize) -> &'static str {
    ["x", "y", "z"][a]
}

fn r6(v: f64) -> Value {
    let v = (v * 10_000.0).round() / 10_000.0 + 0.0;
    if v.fract() == 0.0 { json!(v as i64) } else { json!(v) }
}

/// Java block/item model JSON. Bones are flattened in rest pose; Java allows one rotation axis per
/// cube (angles -45..45; older versions only multiples of 22.5), so anything else is reported.
/// `texture_id` is e.g. `usless_mobs:block/glutlampe`.
pub fn to_java(m: &Model, texture_id: &str, item: bool) -> (Value, Vec<String>) {
    let mut notes = Vec::new();
    let pose = crate::render::Pose::new();
    let bm = crate::render::bone_matrices(m, &pose);
    let (su, sv) = (16.0 / m.tex_w.max(1) as f64, 16.0 / m.tex_h.max(1) as f64);
    let mut elements = Vec::new();
    let mut odd_angle = false;
    for (bi, b) in m.bones.iter().enumerate() {
        // does the bone chain rotate anything? (translation alone is fine: positions are absolute)
        let bone_rotated = b.rotation.iter().any(|x| *x != 0.0)
            || m.ancestors(&b.name).iter().any(|a| m.bone(a).is_some_and(|x| x.rotation.iter().any(|v| *v != 0.0)));
        for c in b.cubes.iter() {
            // world-space from/to of the unrotated box (bone translation only when bones are not rotated)
            let mut from = c.from;
            let mut to = c.to();
            let mut rot_axis: Option<(usize, f64)> = None;
            let mut origin = c.pivot.unwrap_or([0.0; 3]);
            if bone_rotated {
                // bake the bone rotation by transforming the cube centre; the cube's own
                // rotation then only survives if it is a single axis
                let mat = &bm[bi];
                let c0 = [c.from[0] + c.size[0] / 2.0, c.from[1] + c.size[1] / 2.0, c.from[2] + c.size[2] / 2.0];
                let centre = crate::render::apply(mat, c0);
                let half = [c.size[0] / 2.0, c.size[1] / 2.0, c.size[2] / 2.0];
                from = [centre[0] - half[0], centre[1] - half[1], centre[2] - half[2]];
                to = [centre[0] + half[0], centre[1] + half[1], centre[2] + half[2]];
                origin = crate::render::apply(mat, c.pivot.unwrap_or(c0));
                notes.push(format!("{}.{}: Bone-Drehung kann Java nicht, Würfel nur verschoben", b.name, c.name));
            }
            let axes: Vec<usize> = (0..3).filter(|a| c.rotation[*a] != 0.0).collect();
            match axes.len() {
                0 => {}
                1 => {
                    let a = c.rotation[axes[0]];
                    if a.abs() > 45.0 {
                        notes.push(format!("{}.{}: Drehung {a}° ausserhalb -45..45, auf ±45 begrenzt", b.name, c.name));
                    }
                    if (a / 22.5).fract().abs() > 1e-6 {
                        odd_angle = true;
                    }
                    rot_axis = Some((axes[0], a.clamp(-45.0, 45.0)));
                }
                _ => notes.push(format!("{}.{}: Drehung um mehrere Achsen geht in Java nicht, weggelassen", b.name, c.name)),
            }
            let inf = c.inflate;
            let f = [from[0] - inf + 8.0, from[1] - inf, from[2] - inf + 8.0];
            let t = [to[0] + inf + 8.0, to[1] + inf, to[2] + inf + 8.0];
            if f.iter().chain(&t).any(|v| *v < -16.0 || *v > 32.0) {
                notes.push(format!("{}.{}: liegt ausserhalb -16..32, Minecraft lädt das Modell sonst nicht", b.name, c.name));
            }
            let rects: Vec<(String, [f64; 4], i64)> = match &c.uv {
                Uv::Box([u, v]) => box_rects(*u, *v, c.size, c.mirror).into_iter().map(|(n, r)| (n.to_string(), r, 0)).collect(),
                Uv::PerFace(list) => list.iter().map(|x| (x.name.clone(), rect_from_face(x), x.rotation)).collect(),
                _ => Vec::new(),
            };
            let mut faces = Map::new();
            for (name, r, rot) in rects {
                let mut fo = json!({ "uv": [r6(r[0] * su), r6(r[1] * sv), r6(r[2] * su), r6(r[3] * sv)], "texture": "#0" });
                if rot != 0 {
                    fo["rotation"] = json!(rot.rem_euclid(360));
                }
                faces.insert(name, fo);
            }
            let mut e = json!({
                "name": format!("{}_{}", b.name, c.name),
                "from": [r6(f[0]), r6(f[1]), r6(f[2])],
                "to": [r6(t[0]), r6(t[1]), r6(t[2])],
                "faces": faces
            });
            if let Some((ax, ang)) = rot_axis {
                e["rotation"] = json!({ "angle": r6(ang), "axis": axis_name(ax), "origin": [r6(origin[0] + 8.0), r6(origin[1]), r6(origin[2] + 8.0)] });
            }
            elements.push(e);
        }
    }
    if odd_angle {
        notes.push("Drehwinkel, die keine Vielfachen von 22.5° sind, gehen erst ab Minecraft 1.21.6".into());
    }
    if !m.animations.is_empty() {
        notes.push("Java-Block/Item-Modelle haben keine Animationen, weggelassen".into());
    }
    notes.dedup();
    let v = json!({
        "credit": "Made with blockforge",
        "texture_size": [m.tex_w, m.tex_h],
        "textures": { "0": texture_id, "particle": texture_id },
        "elements": elements,
        "display": default_display(item)
    });
    (v, notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bbmodel_roundtrip_keeps_geometry_and_animations() {
        let m = crate::compile(include_str!("../examples/test_mob.bf")).unwrap();
        let tex = texture::generate(&m);
        let bb = crate::export::bbmodel::to_json(&m, &tex).unwrap();
        let l = from_bbmodel(&bb).unwrap();
        assert_eq!(l.model.bones.len(), m.bones.len());
        let n = |m: &Model| m.bones.iter().map(|b| b.cubes.len()).sum::<usize>();
        assert_eq!(n(&l.model), n(&m));
        for (a, b) in m.bones.iter().zip(&l.model.bones) {
            assert_eq!(a.pivot, b.pivot);
            for (c, d) in a.cubes.iter().zip(&b.cubes) {
                assert_eq!(c.from, d.from);
                assert_eq!(c.size, d.size);
            }
        }
        assert_eq!(l.model.animations.len(), m.animations.len());
        let t = l.tex.unwrap();
        assert_eq!((t.w, t.h), (tex.w, tex.h));
    }

    #[test]
    fn face_rect_roundtrip() {
        for name in ["north", "up", "down", "west"] {
            let f = FaceUv { name: name.into(), uv: [3.0, 4.0], size: [5.0, -2.0], rotation: 0 };
            let g = face_from_rect(name, rect_from_face(&f), 0);
            assert_eq!((f.uv, f.size), (g.uv, g.size));
        }
    }

    #[test]
    fn java_export_is_block_space() {
        let m = crate::compile("model t\ntexture 64x64\nbone b pivot 0 0 0\n  cube c size 16 16 16 from -8 0 -8\n").unwrap();
        let (v, _) = to_java(&m, "x:block/t", false);
        assert_eq!(v["elements"][0]["from"], json!([0, 0, 0]));
        assert_eq!(v["elements"][0]["to"], json!([16, 16, 16]));
        assert!(v["display"]["gui"].is_object());
    }

    #[test]
    fn kind_sniffing() {
        assert_eq!(kind(Path::new("a.bbmodel"), ""), Kind::BbModel);
        assert_eq!(kind(Path::new("a.geo.json"), "{\"format_version\":\"1.12.0\",\"minecraft:geometry\":[]}"), Kind::Geo);
        assert_eq!(kind(Path::new("lamp.json"), "{\"parent\":\"block/block\",\"elements\":[]}"), Kind::Java);
        assert_eq!(kind(Path::new("m.bf"), "model x"), Kind::Bf);
    }
}
