//! Animation tools (Blockbench animator features and the dragon's `anim_drache.py` helpers):
//! mirror right->left, bake to linear keys, change speed, and generate starter clips
//! (idle, walk, fly) from bone names.

use crate::anim;
use crate::model::{Animation, Channel, Key, LoopMode, Model, Track};

/// Name of the mirrored bone: `_r`<->`_l`, `right`<->`left`, `r_`<->`l_` (first match).
pub fn mirror_name(n: &str) -> Option<String> {
    let pairs = [("_r_", "_l_"), ("_l_", "_r_"), ("right", "left"), ("left", "right"), ("Right", "Left"), ("Left", "Right")];
    for (a, b) in pairs {
        if n.contains(a) {
            return Some(n.replacen(a, b, 1));
        }
    }
    // German legs: bein_vr / bein_hl (vorne/hinten rechts/links), also with a further part (_vr_u)
    for (a, b) in [("_vr", "_vl"), ("_vl", "_vr"), ("_hr", "_hl"), ("_hl", "_hr")] {
        if let Some(s) = n.strip_suffix(a) {
            return Some(format!("{s}{b}"));
        }
        let mid = format!("{a}_");
        if n.contains(&mid) {
            return Some(n.replacen(&mid, &format!("{b}_"), 1));
        }
    }
    if let Some(s) = n.strip_suffix("_r") {
        return Some(format!("{s}_l"));
    }
    if let Some(s) = n.strip_suffix("_l") {
        return Some(format!("{s}_r"));
    }
    if let Some(s) = n.strip_prefix("r_") {
        return Some(format!("l_{s}"));
    }
    if let Some(s) = n.strip_prefix("l_") {
        return Some(format!("r_{s}"));
    }
    None
}

fn mirror_value(ch: Channel, v: [f64; 3]) -> [f64; 3] {
    match ch {
        // mirror at x = 0: rotations about y and z flip, positions along x flip
        Channel::Rotation => [v[0], -v[1] + 0.0, -v[2] + 0.0],
        Channel::Position => [-v[0] + 0.0, v[1], v[2]],
        Channel::Scale => v,
    }
}

/// Copies tracks of right-side bones (`from_right`) onto the left (or the other way), mirrored.
/// Existing tracks of the target side are replaced. `offset` shifts the copy in time (e.g. half a
/// walk cycle) and wraps for looping clips. Returns the number of tracks written.
pub fn mirror(m: &mut Model, clip: Option<&str>, from_right: bool, offset: f64) -> usize {
    let names: Vec<String> = m.bones.iter().map(|b| b.name.clone()).collect();
    let is_src = |n: &str| {
        let r = n.ends_with("_r") || n.contains("_r_") || n.contains("right") || n.contains("Right") || n.starts_with("r_");
        let l = n.ends_with("_l") || n.contains("_l_") || n.contains("left") || n.contains("Left") || n.starts_with("l_");
        if from_right { r } else { l }
    };
    let mut written = 0;
    for a in m.animations.iter_mut() {
        if clip.is_some_and(|c| c != a.name) {
            continue;
        }
        let len = a.length;
        let looped = a.loop_mode == LoopMode::Loop;
        let mut new_tracks = Vec::new();
        for t in &a.tracks {
            if !is_src(&t.bone) {
                continue;
            }
            let Some(dst) = mirror_name(&t.bone) else { continue };
            if !names.contains(&dst) {
                continue;
            }
            let mut keys: Vec<Key> = t
                .keys
                .iter()
                .map(|k| {
                    let mut time = k.time + offset;
                    if looped && len > 0.0 {
                        time = time.rem_euclid(len);
                    }
                    Key { time, value: mirror_value(t.channel, k.value), ease: k.ease.clone(), line: None }
                })
                .collect();
            keys.sort_by(|a, b| a.time.total_cmp(&b.time));
            if looped && offset != 0.0 && !keys.is_empty() && len > 0.0 {
                // close the loop: same value at 0 and at the end
                let first = keys[0].clone();
                if first.time > 1e-6 {
                    let v = anim::sample(&Track { bone: String::new(), channel: t.channel, keys: keys.clone() }, len);
                    keys.insert(0, Key { time: 0.0, value: v, ease: "linear".into(), line: None });
                }
                let last = keys.last().unwrap().clone();
                if (last.time - len).abs() > 1e-6 {
                    keys.push(Key { time: len, value: keys[0].value, ease: "linear".into(), line: None });
                }
            }
            new_tracks.push(Track { bone: dst, channel: t.channel, keys });
        }
        for nt in new_tracks {
            a.tracks.retain(|t| !(t.bone == nt.bone && t.channel == nt.channel));
            a.tracks.push(nt);
            written += 1;
        }
    }
    written
}

/// Resamples every track at `fps` into linear keys (removes catmullrom/easing/step surprises,
/// makes the file exactly what the preview shows).
pub fn bake(m: &mut Model, clip: Option<&str>, fps: f64) -> usize {
    let mut n = 0;
    for a in m.animations.iter_mut() {
        if clip.is_some_and(|c| c != a.name) {
            continue;
        }
        let steps = ((a.length * fps).round() as usize).max(1);
        for t in a.tracks.iter_mut() {
            let keys: Vec<Key> = (0..=steps)
                .map(|i| {
                    let time = a.length * i as f64 / steps as f64;
                    Key { time: (time * 10_000.0).round() / 10_000.0, value: anim::sample(t, time), ease: "linear".into(), line: None }
                })
                .collect();
            t.keys = keys;
            n += 1;
        }
    }
    n
}

/// Faster (>1) or slower (<1) playback.
pub fn speed(m: &mut Model, clip: Option<&str>, factor: f64) -> usize {
    let mut n = 0;
    for a in m.animations.iter_mut() {
        if clip.is_some_and(|c| c != a.name) {
            continue;
        }
        a.length /= factor;
        for t in a.tracks.iter_mut() {
            for k in t.keys.iter_mut() {
                k.time /= factor;
            }
        }
        for s in a.sounds.iter_mut() {
            s.0 /= factor;
        }
        for e in a.events.iter_mut() {
            e.0 /= factor;
        }
        n += 1;
    }
    n
}

fn has(n: &str, words: &[&str]) -> bool {
    let l = n.to_lowercase();
    words.iter().any(|w| l.contains(w))
}

fn side(n: &str) -> f64 {
    let l = n.to_lowercase();
    if l.ends_with("_l") || l.contains("left") || l.contains("_l_") || l.starts_with("l_") { -1.0 } else { 1.0 }
}

fn front(m: &Model, n: &str) -> bool {
    let l = n.to_lowercase();
    if has(&l, &["front", "vorder", "vbein", "arm"]) {
        return true;
    }
    if has(&l, &["back", "hinter", "hbein", "hind"]) {
        return false;
    }
    // otherwise by position: in front of the model's centre = front leg
    let b = m.bone(n).map(|b| b.pivot[2]).unwrap_or(0.0);
    let zs: Vec<f64> = m.bones.iter().map(|b| b.pivot[2]).collect();
    let mid = zs.iter().sum::<f64>() / zs.len().max(1) as f64;
    b < mid
}

fn track(bone: &str, ch: Channel, len: f64, fps: f64, f: impl Fn(f64) -> [f64; 3]) -> Track {
    let steps = ((len * fps).round() as usize).max(2);
    let keys = (0..=steps)
        .map(|i| {
            let t = len * i as f64 / steps as f64;
            let v = f(t).map(|x| (x * 1000.0).round() / 1000.0 + 0.0);
            Key { time: (t * 10_000.0).round() / 10_000.0, value: v, ease: "linear".into(), line: None }
        })
        .collect();
    Track { bone: bone.to_string(), channel: ch, keys }
}

/// Starter clips from bone names: `idle` (breathing, tail/head sway), `walk` (diagonal leg pairs,
/// body bob, tail), `fly` (wing beat). Replaces a clip with the same name.
pub fn generate(m: &mut Model, kind: &str, length: f64, amp: f64) -> anyhow::Result<usize> {
    use std::f64::consts::TAU;
    let fps = 12.0;
    let bones: Vec<String> = m.bones.iter().map(|b| b.name.clone()).collect();
    let legs: Vec<&String> = bones.iter().filter(|b| has(b, &["leg", "bein"]) && m.bone(b).is_some_and(|x| !x.parent.as_ref().is_some_and(|p| has(p, &["leg", "bein"])))).collect();
    let tails: Vec<&String> = bones.iter().filter(|b| has(b, &["tail", "schwanz"])).collect();
    let necks: Vec<&String> = bones.iter().filter(|b| has(b, &["neck", "hals"])).collect();
    let heads: Vec<&String> = bones.iter().filter(|b| has(b, &["head", "kopf"]) && !has(b, &["headwear"])).collect();
    let wings: Vec<&String> = bones.iter().filter(|b| has(b, &["wing", "fluegel", "flügel"]) && m.bone(b).is_some_and(|x| !x.parent.as_ref().is_some_and(|p| has(p, &["wing", "fluegel"])))).collect();
    let body = bones.iter().find(|b| has(b, &["body", "torso", "rumpf"])).cloned();
    let mut tracks = Vec::new();
    let w = TAU / length;
    match kind {
        "idle" => {
            if let Some(b) = &body {
                tracks.push(track(b, Channel::Position, length, fps, |t| [0.0, 0.3 * amp * (w * t).sin(), 0.0]));
            }
            for (i, n) in necks.iter().enumerate() {
                tracks.push(track(n, Channel::Rotation, length, fps, move |t| [2.0 * amp * (w * t - i as f64 * 0.4).sin(), 0.0, 0.0]));
            }
            for h in &heads {
                tracks.push(track(h, Channel::Rotation, length, fps, |t| [-2.0 * amp * (w * t).sin(), 4.0 * amp * (w * t * 0.5).sin(), 0.0]));
            }
            for (i, n) in tails.iter().enumerate() {
                tracks.push(track(n, Channel::Rotation, length, fps, move |t| [0.0, 6.0 * amp * (w * t - i as f64 * 0.5).sin(), 0.0]));
            }
            for wg in &wings {
                let s = side(wg);
                tracks.push(track(wg, Channel::Rotation, length, fps, move |t| [0.0, 0.0, s * 2.0 * amp * (w * t).sin()]));
            }
        }
        "walk" => {
            anyhow::ensure!(!legs.is_empty(), "keine Bein-Knochen gefunden (Namen mit leg/bein)");
            let quad = legs.len() >= 4;
            for l in &legs {
                // diagonal pairs: front-right with back-left
                let mut ph = if side(l) > 0.0 { 0.0 } else { 0.5 };
                if quad && !front(m, l) {
                    ph += 0.5;
                }
                tracks.push(track(l, Channel::Rotation, length, fps, move |t| [28.0 * amp * (w * t + ph * TAU).sin(), 0.0, 0.0]));
            }
            if let Some(b) = &body {
                tracks.push(track(b, Channel::Position, length, fps, |t| [0.0, 0.5 * amp * (2.0 * w * t).cos().abs() - 0.25 * amp, 0.0]));
                tracks.push(track(b, Channel::Rotation, length, fps, |t| [0.0, 0.0, 2.0 * amp * (w * t).sin()]));
            }
            for h in &heads {
                tracks.push(track(h, Channel::Rotation, length, fps, |t| [3.0 * amp * (2.0 * w * t).sin(), 0.0, 0.0]));
            }
            for (i, n) in tails.iter().enumerate() {
                tracks.push(track(n, Channel::Rotation, length, fps, move |t| [0.0, 10.0 * amp * (w * t - i as f64 * 0.6).sin(), 0.0]));
            }
        }
        "fly" => {
            anyhow::ensure!(!wings.is_empty(), "keine Flügel-Knochen gefunden (Namen mit wing/fluegel)");
            for wg in &wings {
                let s = side(wg);
                tracks.push(track(wg, Channel::Rotation, length, fps, move |t| [0.0, 0.0, s * 40.0 * amp * (w * t).sin()]));
            }
            if let Some(b) = &body {
                tracks.push(track(b, Channel::Position, length, fps, |t| [0.0, -1.0 * amp * (w * t).sin(), 0.0]));
            }
            for l in &legs {
                tracks.push(track(l, Channel::Rotation, length, fps, |_| [35.0, 0.0, 0.0]));
            }
            for (i, n) in tails.iter().enumerate() {
                tracks.push(track(n, Channel::Rotation, length, fps, move |t| [4.0 * amp * (w * t - i as f64 * 0.5).sin(), 0.0, 0.0]));
            }
        }
        o => anyhow::bail!("Clip-Art «{o}» unbekannt (idle, walk, fly)"),
    }
    anyhow::ensure!(!tracks.is_empty(), "keine passenden Knochen für «{kind}» gefunden");
    let n = tracks.len();
    m.animations.retain(|a| a.name != kind);
    m.animations.push(Animation {
        name: kind.to_string(),
        length,
        loop_mode: LoopMode::Loop,
        tracks,
        sounds: Vec::new(),
        events: Vec::new(),
        json_key: None,
        line: None,
    });
    Ok(n)
}
