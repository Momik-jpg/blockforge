//! Import: `.geo.json` (+ optional `.animation.json`) -> `.bf` text, so existing models become
//! editable text. Geometry is written with absolute coordinates (`from`), so nothing moves.
//! Things `.bf` cannot express (Molang, particles, bezier, easing args) are reported, not hidden.

use serde_json::Value;

use crate::model::{Animation, Channel, Key, LoopMode, Model, Track, Uv, Vec3};
use crate::parse::EASINGS;

fn n(v: f64) -> String {
    let v = (v * 1_000_000.0).round() / 1_000_000.0 + 0.0;
    if v.fract() == 0.0 {
        format!("{}", v as i64)
    } else {
        let s = format!("{v:.6}");
        s.trim_end_matches('0').to_string()
    }
}

fn v3(v: Vec3) -> String {
    format!("{} {} {}", n(v[0]), n(v[1]), n(v[2]))
}

fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && s.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
}

/// Writes the model as `.bf`. `texture_file` is written as `texture WxH file …`.
pub fn to_bf(m: &Model, texture_file: Option<&str>, notes: &[String]) -> anyhow::Result<String> {
    let bad: Vec<&str> = m.bones.iter().map(|b| b.name.as_str()).filter(|b| !valid_name(b)).collect();
    if !bad.is_empty() {
        anyhow::bail!("Bone-Namen, die die .bf-Sprache nicht kennt (nur Buchstaben, Ziffern, _ und -; mit Buchstabe oder _ beginnen): {}", bad.join(", "));
    }
    let mut s = String::new();
    s.push_str("# importiert mit blockforge – Koordinaten absolut wie in Blockbench (Pixel, Y oben, front = -z)\n");
    for note in notes {
        s.push_str(&format!("# Hinweis: {note}\n"));
    }
    s.push_str(&format!("\nmodel {}\n", m.name));
    match texture_file {
        Some(f) => s.push_str(&format!("texture {}x{} file {}\n", m.tex_w, m.tex_h, f)),
        None => s.push_str(&format!("texture {}x{}\n", m.tex_w, m.tex_h)),
    }

    // parents must come first in a .bf
    let mut order: Vec<usize> = Vec::new();
    let mut guard = 0;
    while order.len() < m.bones.len() && guard <= m.bones.len() {
        guard += 1;
        for (i, b) in m.bones.iter().enumerate() {
            if order.contains(&i) {
                continue;
            }
            let ready = match &b.parent {
                None => true,
                Some(p) => m.bone_index(p).is_none_or(|pi| order.contains(&pi)),
            };
            if ready {
                order.push(i);
            }
        }
    }
    if order.len() < m.bones.len() {
        anyhow::bail!("Parent-Zyklus in den Bones, Import nicht möglich");
    }

    for i in order {
        let b = &m.bones[i];
        let mut line = format!("\nbone {}", b.name);
        if let Some(p) = &b.parent {
            if m.bone(p).is_some() {
                line.push_str(&format!(" parent {p}"));
            }
        }
        line.push_str(&format!(" pivot {}", v3(b.pivot)));
        if b.rotation.iter().any(|v| *v != 0.0) {
            line.push_str(&format!(" rotate {}", v3(b.rotation)));
        }
        s.push_str(&line);
        s.push('\n');
        for c in &b.cubes {
            let mut l = format!("  cube {} size {} from {}", c.name, v3(c.size), v3(c.from));
            if c.is_rotated() {
                l.push_str(&format!(" rotate {}", v3(c.rotation)));
            }
            if let Some(p) = c.pivot {
                if c.is_rotated() {
                    l.push_str(&format!(" pivot {}", v3(p)));
                }
            }
            if c.inflate != 0.0 {
                l.push_str(&format!(" inflate {}", n(c.inflate)));
            }
            if c.mirror {
                l.push_str(" mirror");
            }
            match &c.uv {
                Uv::Box([u, v]) => l.push_str(&format!(" uv {} {}", n(*u), n(*v))),
                Uv::PerFace(faces) => {
                    for f in faces {
                        l.push_str(&format!(" face {} {} {} {} {}", f.name, n(f.uv[0]), n(f.uv[1]), n(f.size[0]), n(f.size[1])));
                        if f.rotation != 0 {
                            l.push_str(&format!(" rot {}", f.rotation));
                        }
                    }
                }
                _ => {}
            }
            s.push_str(&l);
            s.push('\n');
        }
        for lo in &b.locators {
            let mut l = format!("  locator {} {}", lo.name, v3(lo.offset));
            if let Some(r) = lo.rotation {
                l.push_str(&format!(" rot {}", v3(r)));
            }
            s.push_str(&l);
            s.push('\n');
        }
    }

    for a in &m.animations {
        let lp = match a.loop_mode {
            LoopMode::Loop => " loop",
            LoopMode::Hold => " hold",
            LoopMode::Once => "",
        };
        let key = match &a.json_key {
            Some(k) => format!(" key {k}"),
            None => String::new(),
        };
        s.push_str(&format!("\nanim {} length {}{lp}{key}\n", a.name, n(a.length)));
        for t in &a.tracks {
            let ch = match t.channel {
                Channel::Rotation => "rot",
                Channel::Position => "pos",
                Channel::Scale => "scale",
            };
            for k in &t.keys {
                let ease = if k.ease == "linear" { String::new() } else { format!(" ease {}", k.ease) };
                s.push_str(&format!("  key {} {ch} {} {}{ease}\n", t.bone, n(k.time), v3(k.value)));
            }
        }
        for (t, id) in &a.sounds {
            s.push_str(&format!("  sound {} {id}\n", n(*t)));
        }
        for (t, x) in &a.events {
            s.push_str(&format!("  event {} {x}\n", n(*t)));
        }
    }
    Ok(s)
}

fn num_vec(v: &Value) -> Option<Vec3> {
    match v {
        Value::Number(x) => x.as_f64().map(|f| [f; 3]),
        Value::Array(a) if a.len() == 1 => a[0].as_f64().map(|f| [f; 3]),
        Value::Array(a) if a.len() == 3 => Some([a[0].as_f64()?, a[1].as_f64()?, a[2].as_f64()?]),
        _ => None,
    }
}

fn from_file(ch: Channel, v: Vec3) -> Vec3 {
    match ch {
        Channel::Rotation => [-v[0] + 0.0, -v[1] + 0.0, v[2]],
        Channel::Position => [-v[0] + 0.0, v[1], v[2]],
        Channel::Scale => v,
    }
}

fn ease_name(raw: &str, warn: &mut Vec<String>, ctx: &str) -> String {
    match EASINGS.iter().find(|e| e.eq_ignore_ascii_case(raw)) {
        Some(e) => e.to_string(),
        None => {
            if raw.eq_ignore_ascii_case("none") {
                return "linear".into();
            }
            warn.push(format!("{ctx}: Easing «{raw}» gibt es in GeckoLib nicht, als linear übernommen"));
            "linear".into()
        }
    }
}

/// Reads a `.animation.json` into the model. Returns notes about anything that was simplified.
pub fn animations_from_json(m: &mut Model, v: &Value) -> Vec<String> {
    let mut warn = Vec::new();
    let Some(anims) = v.get("animations").and_then(|a| a.as_object()) else {
        warn.push("keine «animations» gefunden".into());
        return warn;
    };
    for (full, a) in anims {
        // short name: last part of the key; full key is kept if it differs from the default
        let mut short: String = full.rsplit('.').next().unwrap_or(full).chars().map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' }).collect();
        if short.is_empty() || short.chars().next().unwrap().is_ascii_digit() {
            short = format!("anim_{short}");
        }
        let base = short.clone();
        let mut i = 2;
        while m.animations.iter().any(|x| x.name == short) {
            short = format!("{base}_{i}");
            i += 1;
        }
        let default_key = format!("animation.{}.{}", m.name, short);
        let loop_mode = match a.get("loop") {
            Some(Value::Bool(true)) => LoopMode::Loop,
            Some(Value::String(s)) if s == "loop" || s == "true" => LoopMode::Loop,
            Some(Value::String(s)) if s == "hold_on_last_frame" => LoopMode::Hold,
            _ => LoopMode::Once,
        };
        let mut anim = Animation {
            name: short.clone(),
            length: 0.0,
            loop_mode,
            tracks: Vec::new(),
            sounds: Vec::new(),
            events: Vec::new(),
            json_key: (full != &default_key).then(|| full.clone()),
            line: None,
        };
        let ctx = format!("Animation {short}");
        for (bone, channels) in a.get("bones").and_then(|b| b.as_object()).into_iter().flatten() {
            for (ckey, ch) in [("rotation", Channel::Rotation), ("position", Channel::Position), ("scale", Channel::Scale)] {
                let Some(val) = channels.get(ckey) else { continue };
                let mut keys: Vec<Key> = Vec::new();
                let mut push = |t: f64, v: Vec3, ease: String| keys.push(Key { time: t, value: from_file(ch, v), ease, line: None });
                if let Some(c) = num_vec(val) {
                    push(0.0, c, "linear".into());
                } else if let Some(o) = val.as_object() {
                    if let Some(c) = o.get("vector").and_then(num_vec) {
                        push(0.0, c, "linear".into());
                    } else {
                        let mut entries: Vec<(f64, &Value)> =
                            o.iter().filter_map(|(k, x)| k.parse::<f64>().ok().map(|t| (t, x))).collect();
                        entries.sort_by(|a, b| a.0.total_cmp(&b.0));
                        let mut prev: Option<Vec3> = None;
                        for (t, kv) in entries {
                            let (value, ease) = match kv {
                                Value::Object(ko) => {
                                    let e = ko.get("lerp_mode").or(ko.get("easing")).and_then(|x| x.as_str());
                                    if ko.contains_key("easingArgs") {
                                        warn.push(format!("{ctx}: easingArgs bei {bone} {ckey} @{t} werden nicht übernommen"));
                                    }
                                    let post = ko.get("post").and_then(num_vec);
                                    let pre = ko.get("pre").and_then(num_vec);
                                    let vector = ko.get("vector").and_then(num_vec);
                                    match (vector, pre, post) {
                                        (Some(v), _, _) => (Some(v), e.map(|x| ease_name(x, &mut warn, &ctx)).unwrap_or("linear".into())),
                                        (None, Some(p), Some(q)) if p != q => {
                                            // a jump: holds the previous value, then switches to post
                                            if prev.is_some_and(|pv| pv != p) {
                                                warn.push(format!("{ctx}: {bone} {ckey} @{t}: pre-Wert weicht vom vorigen Keyframe ab, als Sprung (step) übernommen"));
                                            }
                                            (Some(q), "step".into())
                                        }
                                        (None, p, q) => (q.or(p), e.map(|x| ease_name(x, &mut warn, &ctx)).unwrap_or("linear".into())),
                                    }
                                }
                                other => (num_vec(other), "linear".to_string()),
                            };
                            match value {
                                Some(v) => {
                                    prev = Some(v);
                                    push(t, v, ease);
                                }
                                None => warn.push(format!("{ctx}: {bone} {ckey} @{t} enthält Molang oder Unbekanntes, übersprungen")),
                            }
                        }
                    }
                } else {
                    warn.push(format!("{ctx}: {bone} {ckey} ist Molang, übersprungen"));
                }
                if !keys.is_empty() {
                    anim.tracks.push(Track { bone: bone.clone(), channel: ch, keys });
                }
            }
        }
        // keys after the declared end are never played: cut them off at the end instead of
        // making the clip (and its loop) longer
        if let Some(end) = a.get("animation_length").and_then(|x| x.as_f64()).filter(|x| *x >= 0.05) {
            for t in anim.tracks.iter_mut() {
                let cut = t.keys.iter().position(|k| k.time > end + 1e-6);
                if let Some(i) = cut {
                    if matches!(t.keys[i].ease.as_str(), "linear" | "step") {
                        let value = crate::anim::sample(t, end);
                        let ends_there = i > 0 && (t.keys[i - 1].time - end).abs() < 1e-6;
                        t.keys.truncate(i);
                        if !ends_there {
                            t.keys.push(Key { time: end, value, ease: "linear".into(), line: None });
                        }
                    }
                }
            }
        }
        let max_t = anim.tracks.iter().flat_map(|t| t.keys.iter().map(|k| k.time)).fold(0.0, f64::max);
        anim.length = a.get("animation_length").and_then(|x| x.as_f64()).unwrap_or(max_t).max(max_t).max(0.05);
        for (t, x) in a.get("sound_effects").and_then(|s| s.as_object()).into_iter().flatten() {
            let first = if x.is_array() { x.get(0) } else { Some(x) };
            if x.is_array() {
                warn.push(format!("{ctx}: mehrere Sounds @{t}, nur der erste übernommen"));
            }
            if let (Ok(t), Some(id)) = (t.parse::<f64>(), first.and_then(|f| f.get("effect")).and_then(|e| e.as_str())) {
                anim.sounds.push((t, id.to_string()));
            }
        }
        if a.get("particle_effects").is_some() {
            warn.push(format!("{ctx}: particle_effects kennt die .bf noch nicht, weggelassen"));
        }
        for (t, x) in a.get("timeline").and_then(|s| s.as_object()).into_iter().flatten() {
            let text = match x {
                Value::String(s) => s.clone(),
                Value::Array(a) => a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join(";"),
                _ => continue,
            };
            if let Ok(t) = t.parse::<f64>() {
                anim.events.push((t, text.replace('\n', " ")));
            }
        }
        m.animations.push(anim);
    }
    warn
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{anim, export::geo};
    use serde_json::json;

    #[test]
    fn geo_round_trip_keeps_per_face_uv_and_locators() {
        let src = json!({
            "format_version": "1.12.0",
            "minecraft:geometry": [{
                "description": {"identifier": "geometry.x", "texture_width": 32, "texture_height": 32},
                "bones": [
                    {"name": "child", "parent": "root", "pivot": [1, 2, 3]},
                    {"name": "root", "pivot": [0, 0, 0], "rotation": [5, 0, 0],
                     "cubes": [
                        {"origin": [-2, 0, -2], "size": [4, 4, 4], "uv": [0, 0], "mirror": true},
                        {"origin": [0, 4, 0], "size": [2, 2, 2], "rotation": [0, 45, 0],
                         "uv": {"north": {"uv": [16, 0], "uv_size": [2, 2]}, "up": {"uv": [20, 2], "uv_size": [-2, -2], "uv_rotation": 90}}}
                     ],
                     "locators": {"hand": [1, 2, 3], "eye": {"offset": [0, 5, -1], "rotation": [0, 90, 0]}}}
                ]
            }]
        });
        let m1 = geo::from_json(&src).unwrap();
        let bf = to_bf(&m1, None, &[]).unwrap();
        let m2 = crate::compile(&bf).unwrap();
        // parent order fixed, everything else identical in the exported file
        let (a, b) = (geo::to_json(&m1), geo::to_json(&m2));
        let sort = |v: &Value| {
            let mut bones = v["minecraft:geometry"][0]["bones"].as_array().unwrap().clone();
            bones.sort_by_key(|b| b["name"].as_str().unwrap().to_string());
            bones
        };
        assert_eq!(sort(&a), sort(&b));
        assert!(bf.find("bone root").unwrap() < bf.find("bone child").unwrap());
        // missing pivot on a rotated cube became [0,0,0] like GeckoLib
        assert!(bf.contains("pivot 0 0 0"));
    }

    #[test]
    fn animation_import() {
        let mut m = crate::compile("model mob\nbone arm\ncube c size 1 1 1 at 0 0 0").unwrap();
        let a = json!({"format_version": "1.8.0", "animations": {
            "animation.mob.walk": {"loop": true, "animation_length": 1,
                "bones": {"arm": {
                    "rotation": {"0.0": [0, 0, 0], "0.5": {"vector": [-30, 10, 5], "easing": "easeInOutSine"}, "1.0": {"pre": [-30, 10, 5], "post": [0, 0, 0]}},
                    "position": [0, "math.sin(q.anim_time)", 0]
                }},
                "timeline": {"0.5": ["a", "b"]}
            },
            "animation.other.hit": {"loop": "hold_on_last_frame", "bones": {"arm": {"scale": 1.5}}}
        }});
        let w = animations_from_json(&mut m, &a);
        assert!(w.iter().any(|x| x.contains("Molang")), "{w:?}");
        let walk = &m.animations[0];
        assert_eq!(walk.name, "walk");
        assert!(walk.json_key.is_none());
        assert_eq!(walk.tracks[0].keys[1].value, [30.0, -10.0, 5.0]); // flipped back to editor space
        assert_eq!(walk.tracks[0].keys[2].ease, "step");
        assert_eq!(walk.events[0].1, "a;b");
        let hit = &m.animations[1];
        assert_eq!(hit.json_key.as_deref(), Some("animation.other.hit"));
        assert_eq!(hit.loop_mode, LoopMode::Hold);
        // round trip through .bf gives the same animation file
        let bf = to_bf(&m, None, &[]).unwrap();
        let m2 = crate::compile(&bf).unwrap();
        assert_eq!(anim::to_json(&m), anim::to_json(&m2));
    }
}
