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

/// Removes keys that straight lines between the remaining ones reproduce within `tol` (degrees,
/// pixels; a tenth of it for scale). Baked clips become editable again. Segments with an easing
/// keep both ends. Returns the number of keys before and after.
pub fn simplify(m: &mut Model, clip: Option<&str>, tol: f64) -> (usize, usize) {
    let (mut before, mut after) = (0, 0);
    for t in m.animations.iter_mut().filter(|a| clip.is_none_or(|c| c == a.name)).flat_map(|a| a.tracks.iter_mut()) {
        let k = &t.keys;
        before += k.len();
        let tol = if t.channel == Channel::Scale { tol / 10.0 } else { tol } + 1e-9;
        let mut keep = vec![false; k.len()];
        if let Some(l) = keep.last_mut() {
            *l = true;
            keep[0] = true;
        }
        let mut open = Vec::new();
        let mut from = 0;
        for i in 1..k.len() {
            let eased = k[i].ease != "linear";
            // catmullrom also bends towards the keys around it
            let near = k[i].ease == "catmullrom" || k.get(i + 1).is_some_and(|n| n.ease == "catmullrom");
            if eased || near || k.get(i + 1).is_some_and(|n| n.ease != "linear") || i + 1 == k.len() {
                keep[i] = true;
                if !eased {
                    open.push((from, i));
                }
                from = i;
            }
        }
        while let Some((a, b)) = open.pop() {
            let mut worst = (0.0, a);
            for i in a + 1..b {
                let x = (k[i].time - k[a].time) / (k[b].time - k[a].time).max(1e-9);
                let e = (0..3).map(|c| (k[a].value[c] + (k[b].value[c] - k[a].value[c]) * x - k[i].value[c]).abs()).fold(0.0, f64::max);
                if e > worst.0 {
                    worst = (e, i);
                }
            }
            if worst.0 > tol {
                keep[worst.1] = true;
                open.push((a, worst.1));
                open.push((worst.1, b));
            }
        }
        let mut i = 0;
        t.keys.retain(|_| {
            i += 1;
            keep[i - 1]
        });
        // a value that never changes needs one key
        if t.keys.len() == 2 && t.keys[0].value == t.keys[1].value {
            t.keys.truncate(1);
        }
        after += t.keys.len();
    }
    (before, after)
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
/// body bob, tail), `fly` (wing beat), and the one-shot clips `attack` (wind-up and lunge), `roar`,
/// `hurt` (flinch) and `death` (falls on its side and stays there). Replaces a clip with the same name.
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
    let jaws: Vec<&String> = bones.iter().filter(|b| has(b, &["jaw", "kiefer"])).collect();
    let arms: Vec<&String> = bones
        .iter()
        .filter(|b| has(b, &["arm"]) && !has(b, &["wing", "fluegel", "flügel", "armor"]) && m.bone(b).is_some_and(|x| !x.parent.as_ref().is_some_and(|p| has(p, &["arm"]))))
        .collect();
    let mut tracks = Vec::new();
    let mut loop_mode = LoopMode::Loop;
    let w = TAU / length;
    // smooth value through (share of the clip, value) points
    let curve = |points: &'static [(f64, f64)]| {
        move |t: f64| {
            let x = (t / length).clamp(0.0, 1.0);
            let i = points.iter().rposition(|p| p.0 <= x).unwrap_or(0).min(points.len() - 2);
            let (a, b) = (points[i], points[i + 1]);
            let s = ((x - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
            a.1 + (b.1 - a.1) * s * s * (3.0 - 2.0 * s)
        }
    };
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
        "attack" => {
            loop_mode = LoopMode::Once;
            // back while winding up, then a fast hit and a slow return
            let hit = curve(&[(0.0, 0.0), (0.35, -0.5), (0.5, 1.0), (0.62, 0.9), (1.0, 0.0)]);
            if let Some(b) = &body {
                tracks.push(track(b, Channel::Position, length, 24.0, |t| [0.0, 0.0, -3.0 * amp * hit(t)]));
            }
            let share = 1.0 / necks.len().max(1) as f64;
            for n in &necks {
                tracks.push(track(n, Channel::Rotation, length, 24.0, |t| [-30.0 * share * amp * hit(t), 0.0, 0.0]));
            }
            for h in &heads {
                tracks.push(track(h, Channel::Rotation, length, 24.0, |t| [if necks.is_empty() { -20.0 } else { 18.0 } * amp * hit(t), 0.0, 0.0]));
            }
            let bite = curve(&[(0.0, 0.0), (0.2, 0.0), (0.42, 1.0), (0.52, 0.0), (1.0, 0.0)]);
            for j in &jaws {
                tracks.push(track(j, Channel::Rotation, length, 24.0, |t| [-28.0 * amp * bite(t), 0.0, 0.0]));
            }
            for a in &arms {
                let k = if side(a) > 0.0 { 1.0 } else { 0.35 };
                let swing = curve(&[(0.0, 0.0), (0.35, 1.2), (0.52, 0.25), (1.0, 0.0)]);
                tracks.push(track(a, Channel::Rotation, length, 24.0, move |t| [90.0 * k * amp * swing(t), 0.0, 0.0]));
            }
            for (i, n) in tails.iter().enumerate() {
                tracks.push(track(n, Channel::Rotation, length, 24.0, move |t| [0.0, 5.0 * amp * (w * t - i as f64 * 0.4).sin() * (std::f64::consts::PI * t / length).sin(), 0.0]));
            }
        }
        "roar" => {
            loop_mode = LoopMode::Once;
            let up = curve(&[(0.0, 0.0), (0.25, 1.0), (0.75, 1.0), (1.0, 0.0)]);
            let open = curve(&[(0.0, 0.0), (0.18, 0.0), (0.32, 1.0), (0.72, 1.0), (0.85, 0.0), (1.0, 0.0)]);
            let share = 1.0 / necks.len().max(1) as f64;
            for n in &necks {
                tracks.push(track(n, Channel::Rotation, length, 24.0, |t| [24.0 * share * amp * up(t), 0.0, 0.0]));
            }
            for h in &heads {
                // a fine tremble while the mouth is open
                tracks.push(track(h, Channel::Rotation, length, 24.0, |t| [10.0 * amp * up(t), 0.0, 1.5 * amp * open(t) * (TAU * 6.0 * t).sin()]));
            }
            for j in &jaws {
                tracks.push(track(j, Channel::Rotation, length, 24.0, |t| [-32.0 * amp * open(t), 0.0, 0.0]));
            }
            for wg in &wings {
                let s = side(wg);
                tracks.push(track(wg, Channel::Rotation, length, 24.0, move |t| [0.0, 0.0, s * 25.0 * amp * up(t)]));
            }
            for a in &arms {
                let s = side(a);
                tracks.push(track(a, Channel::Rotation, length, 24.0, move |t| [0.0, 0.0, s * 35.0 * amp * up(t)]));
            }
        }
        "hurt" => {
            loop_mode = LoopMode::Once;
            let flinch = curve(&[(0.0, 0.0), (0.2, 1.0), (1.0, 0.0)]);
            if let Some(b) = &body {
                tracks.push(track(b, Channel::Position, length, 24.0, |t| [0.0, 0.0, 1.5 * amp * flinch(t)]));
                tracks.push(track(b, Channel::Rotation, length, 24.0, |t| [0.0, 0.0, 5.0 * amp * flinch(t) * (TAU * 2.0 * t / length).cos()]));
            }
            let share = 1.0 / necks.len().max(1) as f64;
            for n in &necks {
                tracks.push(track(n, Channel::Rotation, length, 24.0, |t| [14.0 * share * amp * flinch(t), 0.0, 0.0]));
            }
            for h in &heads {
                tracks.push(track(h, Channel::Rotation, length, 24.0, |t| [12.0 * amp * flinch(t), 8.0 * amp * flinch(t), 0.0]));
            }
        }
        "death" => {
            loop_mode = LoopMode::Hold;
            let roots: Vec<&String> = bones.iter().filter(|b| m.bone(b).is_some_and(|x| x.parent.is_none())).collect();
            anyhow::ensure!(roots.len() == 1, "death braucht genau einen Wurzel-Knochen, hier sind es {}: die Knochen unter einen gemeinsamen Knochen hängen (edit --parent)", roots.len());
            let fall = curve(&[(0.0, 0.0), (0.15, 0.04), (0.6, 1.0), (0.7, 0.96), (0.8, 1.0), (1.0, 1.0)]);
            let limp = curve(&[(0.0, 0.0), (0.7, 1.0), (1.0, 1.0)]);
            tracks.push(track(roots[0], Channel::Rotation, length, 24.0, |t| [0.0, 0.0, 90.0 * fall(t)]));
            for h in &heads {
                tracks.push(track(h, Channel::Rotation, length, 24.0, |t| [-15.0 * amp * limp(t), 0.0, 0.0]));
            }
            for l in &legs {
                let s = if front(m, l) { 1.0 } else { -1.0 };
                tracks.push(track(l, Channel::Rotation, length, 24.0, move |t| [s * 18.0 * amp * limp(t), 0.0, 0.0]));
            }
            // the body lies on the floor: lift the root by whatever would go below it
            let probe = Animation { name: String::new(), length, loop_mode, tracks: tracks.clone(), sounds: Vec::new(), events: Vec::new(), json_key: None, line: None };
            let rest = crate::geom::bounds(m, &crate::render::Pose::new()).0[1];
            tracks.push(track(roots[0], Channel::Position, length, 24.0, |t| {
                [0.0, rest - crate::geom::bounds(m, &anim::pose_at(&probe, t)).0[1], 0.0]
            }));
        }
        o => anyhow::bail!("Clip-Art «{o}» unbekannt (idle, walk, fly, attack, roar, hurt, death)"),
    }
    anyhow::ensure!(!tracks.is_empty(), "keine passenden Knochen für «{kind}» gefunden");
    let n = tracks.len();
    m.animations.retain(|a| a.name != kind);
    m.animations.push(Animation {
        name: kind.to_string(),
        length,
        loop_mode,
        tracks,
        sounds: Vec::new(),
        events: Vec::new(),
        json_key: None,
        line: None,
    });
    Ok(n)
}
