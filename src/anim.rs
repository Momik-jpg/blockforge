//! Animation sampling (for previews) and `.animation.json` export (formats.md §3).
//! Keyframes are stored in editor space; export flips rotation x/y and position x.

use serde_json::{json, Map, Value};

use crate::model::{Animation, Channel, Key, LoopMode, Model, Track, Vec3};
use crate::render::{BonePose, Pose};

fn ease(name: &str, x: f64) -> f64 {
    use std::f64::consts::PI;
    let x = x.clamp(0.0, 1.0);
    let out_bounce = |x: f64| {
        let (n1, d1) = (7.5625, 2.75);
        if x < 1.0 / d1 {
            n1 * x * x
        } else if x < 2.0 / d1 {
            let x = x - 1.5 / d1;
            n1 * x * x + 0.75
        } else if x < 2.5 / d1 {
            let x = x - 2.25 / d1;
            n1 * x * x + 0.9375
        } else {
            let x = x - 2.625 / d1;
            n1 * x * x + 0.984375
        }
    };
    let (c1, c3) = (1.70158, 2.70158);
    let c2 = c1 * 1.525;
    let c4 = 2.0 * PI / 3.0;
    let c5 = 2.0 * PI / 4.5;
    match name {
        "easeInSine" => 1.0 - (x * PI / 2.0).cos(),
        "easeOutSine" => (x * PI / 2.0).sin(),
        "easeInOutSine" => -((PI * x).cos() - 1.0) / 2.0,
        "easeInQuad" => x * x,
        "easeOutQuad" => 1.0 - (1.0 - x).powi(2),
        "easeInOutQuad" => if x < 0.5 { 2.0 * x * x } else { 1.0 - (-2.0 * x + 2.0).powi(2) / 2.0 },
        "easeInCubic" => x.powi(3),
        "easeOutCubic" => 1.0 - (1.0 - x).powi(3),
        "easeInOutCubic" => if x < 0.5 { 4.0 * x.powi(3) } else { 1.0 - (-2.0 * x + 2.0).powi(3) / 2.0 },
        "easeInQuart" => x.powi(4),
        "easeOutQuart" => 1.0 - (1.0 - x).powi(4),
        "easeInOutQuart" => if x < 0.5 { 8.0 * x.powi(4) } else { 1.0 - (-2.0 * x + 2.0).powi(4) / 2.0 },
        "easeInQuint" => x.powi(5),
        "easeOutQuint" => 1.0 - (1.0 - x).powi(5),
        "easeInOutQuint" => if x < 0.5 { 16.0 * x.powi(5) } else { 1.0 - (-2.0 * x + 2.0).powi(5) / 2.0 },
        "easeInExpo" => if x == 0.0 { 0.0 } else { 2f64.powf(10.0 * x - 10.0) },
        "easeOutExpo" => if x == 1.0 { 1.0 } else { 1.0 - 2f64.powf(-10.0 * x) },
        "easeInOutExpo" => {
            if x == 0.0 || x == 1.0 {
                x
            } else if x < 0.5 {
                2f64.powf(20.0 * x - 10.0) / 2.0
            } else {
                (2.0 - 2f64.powf(-20.0 * x + 10.0)) / 2.0
            }
        }
        "easeInCirc" => 1.0 - (1.0 - x * x).sqrt(),
        "easeOutCirc" => (1.0 - (x - 1.0).powi(2)).sqrt(),
        "easeInOutCirc" => {
            if x < 0.5 {
                (1.0 - (1.0 - (2.0 * x).powi(2)).sqrt()) / 2.0
            } else {
                ((1.0 - (-2.0 * x + 2.0).powi(2)).sqrt() + 1.0) / 2.0
            }
        }
        "easeInBack" => c3 * x.powi(3) - c1 * x * x,
        "easeOutBack" => 1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2),
        "easeInOutBack" => {
            if x < 0.5 {
                ((2.0 * x).powi(2) * ((c2 + 1.0) * 2.0 * x - c2)) / 2.0
            } else {
                ((2.0 * x - 2.0).powi(2) * ((c2 + 1.0) * (x * 2.0 - 2.0) + c2) + 2.0) / 2.0
            }
        }
        "easeInElastic" => {
            if x == 0.0 || x == 1.0 { x } else { -(2f64.powf(10.0 * x - 10.0)) * ((x * 10.0 - 10.75) * c4).sin() }
        }
        "easeOutElastic" => {
            if x == 0.0 || x == 1.0 { x } else { 2f64.powf(-10.0 * x) * ((x * 10.0 - 0.75) * c4).sin() + 1.0 }
        }
        "easeInOutElastic" => {
            if x == 0.0 || x == 1.0 {
                x
            } else if x < 0.5 {
                -(2f64.powf(20.0 * x - 10.0) * ((20.0 * x - 11.125) * c5).sin()) / 2.0
            } else {
                (2f64.powf(-20.0 * x + 10.0) * ((20.0 * x - 11.125) * c5).sin()) / 2.0 + 1.0
            }
        }
        "easeInBounce" => 1.0 - out_bounce(1.0 - x),
        "easeOutBounce" => out_bounce(x),
        "easeInOutBounce" => {
            if x < 0.5 { (1.0 - out_bounce(1.0 - 2.0 * x)) / 2.0 } else { (1.0 + out_bounce(2.0 * x - 1.0)) / 2.0 }
        }
        _ => x, // linear
    }
}

fn catmull(p0: f64, p1: f64, p2: f64, p3: f64, t: f64) -> f64 {
    0.5 * ((2.0 * p1)
        + (-p0 + p2) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
        + (-p0 + 3.0 * p1 - 3.0 * p2 + p3) * t * t * t)
}

/// Value of a track at time `t` (seconds), using the easing of the keyframe being moved to.
pub fn sample(track: &Track, t: f64) -> Vec3 {
    let k = &track.keys;
    if k.is_empty() {
        return if track.channel == Channel::Scale { [1.0; 3] } else { [0.0; 3] };
    }
    if t <= k[0].time {
        return k[0].value;
    }
    let last = k.len() - 1;
    if t >= k[last].time {
        return k[last].value;
    }
    let i = k.iter().rposition(|x| x.time <= t).unwrap(); // segment k[i] -> k[i+1]
    let (a, b) = (&k[i], &k[i + 1]);
    let x = (t - a.time) / (b.time - a.time);
    match b.ease.as_str() {
        "step" => a.value,
        "catmullrom" => {
            let p0 = if i > 0 { k[i - 1].value } else { a.value };
            let p3 = if i + 2 <= last { k[i + 2].value } else { b.value };
            [0, 1, 2].map(|c| catmull(p0[c], a.value[c], b.value[c], p3[c], x))
        }
        e => {
            let y = ease(e, x);
            [0, 1, 2].map(|c| a.value[c] + (b.value[c] - a.value[c]) * y)
        }
    }
}

/// Pose of all animated bones at time `t`; looping animations wrap, others clamp.
pub fn pose_at(a: &Animation, t: f64) -> Pose {
    let t = match a.loop_mode {
        LoopMode::Loop if a.length > 0.0 => t.rem_euclid(a.length),
        _ => t.clamp(0.0, a.length),
    };
    pose_raw(a, t)
}

/// Like `pose_at` without wrapping or clamping, so the end of a loop can be compared to its start.
pub fn pose_raw(a: &Animation, t: f64) -> Pose {
    let mut pose = Pose::new();
    for tr in &a.tracks {
        let v = sample(tr, t);
        let p = pose.entry(tr.bone.clone()).or_insert_with(BonePose::default);
        match tr.channel {
            Channel::Rotation => p.rot = v,
            Channel::Position => p.pos = v,
            Channel::Scale => p.scale = v,
        }
    }
    pose
}

fn num(v: f64) -> Value {
    let v = (v * 1_000_000.0).round() / 1_000_000.0 + 0.0;
    if v.fract() == 0.0 { json!(v as i64) } else { json!(v) }
}

fn time_key(t: f64) -> String {
    let s = format!("{:.4}", t);
    let s = s.trim_end_matches('0');
    if s.ends_with('.') { format!("{s}0") } else { s.to_string() }
}

fn to_file(channel: Channel, v: Vec3) -> Value {
    let f = match channel {
        Channel::Rotation => [-v[0], -v[1], v[2]],
        Channel::Position => [-v[0], v[1], v[2]],
        Channel::Scale => v,
    };
    json!([num(f[0]), num(f[1]), num(f[2])])
}

fn key_json(channel: Channel, prev: Option<&Key>, k: &Key) -> Value {
    match (k.ease.as_str(), prev) {
        ("linear", _) | (_, None) => to_file(channel, k.value),
        // a step: hold the previous value until this moment, then jump
        ("step", Some(p)) => json!({ "pre": to_file(channel, p.value), "post": to_file(channel, k.value) }),
        (e, _) => json!({ "vector": to_file(channel, k.value), "easing": e }),
    }
}

pub fn to_json(m: &Model) -> Value {
    let mut anims = Map::new();
    for a in &m.animations {
        let mut o = Map::new();
        match a.loop_mode {
            LoopMode::Loop => {
                o.insert("loop".into(), json!(true));
            }
            LoopMode::Hold => {
                o.insert("loop".into(), json!("hold_on_last_frame"));
            }
            LoopMode::Once => {}
        }
        o.insert("animation_length".into(), num(a.length));
        let mut bones = Map::new();
        for tr in &a.tracks {
            let entry = bones.entry(tr.bone.clone()).or_insert_with(|| json!({}));
            let mut keys = Map::new();
            for (i, k) in tr.keys.iter().enumerate() {
                let prev = if i > 0 { tr.keys.get(i - 1) } else { None };
                keys.insert(time_key(k.time), key_json(tr.channel, prev, k));
            }
            entry.as_object_mut().unwrap().insert(tr.channel.json_key().into(), Value::Object(keys));
        }
        if !bones.is_empty() {
            o.insert("bones".into(), Value::Object(bones));
        }
        if !a.sounds.is_empty() {
            let s: Map<String, Value> =
                a.sounds.iter().map(|(t, id)| (time_key(*t), json!({ "effect": id }))).collect();
            o.insert("sound_effects".into(), Value::Object(s));
        }
        if !a.events.is_empty() {
            let s: Map<String, Value> = a.events.iter().map(|(t, x)| (time_key(*t), json!(x))).collect();
            o.insert("timeline".into(), Value::Object(s));
        }
        anims.insert(a.key(&m.name), Value::Object(o));
    }
    json!({ "format_version": "1.8.0", "animations": anims })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn anim(src: &str) -> Model {
        crate::compile(&format!("model t\nbone b pivot 0 0 0\ncube c size 2 2 2 at 0 0 0\n{src}")).unwrap()
    }

    #[test]
    fn linear_and_clamping() {
        let m = anim("anim a length 2\nkey b rot 0 0 0 0\nkey b rot 2 90 0 0");
        let tr = &m.animations[0].tracks[0];
        assert_eq!(sample(tr, 1.0), [45.0, 0.0, 0.0]);
        assert_eq!(sample(tr, -1.0), [0.0; 3]);
        assert_eq!(sample(tr, 5.0), [90.0, 0.0, 0.0]);
    }

    #[test]
    fn step_holds_until_the_key() {
        let m = anim("anim a length 1\nkey b rot 0 0 0 0\nkey b rot 1 90 0 0 ease step");
        let tr = &m.animations[0].tracks[0];
        assert_eq!(sample(tr, 0.99), [0.0; 3]);
        assert_eq!(sample(tr, 1.0), [90.0, 0.0, 0.0]);
    }

    #[test]
    fn easing_ends_match_keys() {
        for e in crate::parse::EASINGS {
            if *e == "step" || *e == "catmullrom" {
                continue;
            }
            assert!((ease(e, 0.0)).abs() < 1e-9, "{e} at 0");
            assert!((ease(e, 1.0) - 1.0).abs() < 1e-9, "{e} at 1");
        }
    }

    #[test]
    fn swing_loops_seamlessly() {
        let m = anim("anim walk length 1 loop\nswing b rot x 30");
        let a = &m.animations[0];
        let tr = &a.tracks[0];
        assert_eq!(tr.keys.len(), 9);
        assert!((sample(tr, 0.25)[0] - 30.0).abs() < 1e-6);
        assert!((sample(tr, 0.75)[0] + 30.0).abs() < 1e-6);
        assert_eq!(sample(tr, 0.0), sample(tr, 1.0));
        // loop wraps time
        assert_eq!(pose_at(a, 1.25)["b"].rot, pose_at(a, 0.25)["b"].rot);
    }

    #[test]
    fn export_flips_and_formats() {
        let m = anim(
            "anim wave length 1 hold\nkey b rot 0 0 0 0\nkey b rot 0.5 10 20 30 ease easeInOutSine\n\
             key b rot 1 0 0 0 ease step\nkey b pos 0 3 1 2\nsound 0.5 mod:wave\nevent 1 hide_arm",
        );
        let j = to_json(&m);
        let a = &j["animations"]["animation.t.wave"];
        assert_eq!(j["format_version"], json!("1.8.0"));
        assert_eq!(a["loop"], json!("hold_on_last_frame"));
        assert_eq!(a["animation_length"], json!(1));
        let rot = &a["bones"]["b"]["rotation"];
        assert_eq!(rot["0.0"], json!([0, 0, 0]));
        assert_eq!(rot["0.5"], json!({ "vector": [-10, -20, 30], "easing": "easeInOutSine" }));
        assert_eq!(rot["1.0"], json!({ "pre": [-10, -20, 30], "post": [0, 0, 0] }));
        assert_eq!(a["bones"]["b"]["position"]["0.0"], json!([-3, 1, 2]));
        assert_eq!(a["sound_effects"]["0.5"], json!({ "effect": "mod:wave" }));
        assert_eq!(a["timeline"]["1.0"], json!("hide_arm"));
    }

    #[test]
    fn once_has_no_loop_key() {
        let m = anim("anim a length 1\nkey b rot 0 0 0 0");
        assert!(to_json(&m)["animations"]["animation.t.a"].get("loop").is_none());
    }
}
