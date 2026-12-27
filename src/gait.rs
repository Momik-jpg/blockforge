//! Walking with planted feet: the path of every foot is fixed first (straight and level while it carries
//! weight, a lifted arc while it swings forward), then hip and knee are solved from it. Because a standing
//! foot moves backwards at a constant speed, the clip also has one true walking speed that is reported,
//! so that the game can play it without sliding.

use crate::geom::{apply_dir, inverse};
use crate::model::{Animation, Channel, Key, LoopMode, Model, Track, Vec3};
use crate::render::{BonePose, Mat, Pose, apply, bone_matrices, cube_corners, ident};
use std::f64::consts::TAU;

const LEG: [&str; 11] = ["leg", "bein", "foot", "fuss", "paw", "pfote", "hoof", "huf", "shin", "knee", "knie"];
const FOOT: [&str; 7] = ["foot", "fuss", "paw", "pfote", "hoof", "huf", "toe"];

fn has(n: &str, words: &[&str]) -> bool {
    let l = n.to_lowercase();
    words.iter().any(|w| l.contains(w))
}

pub struct Gait {
    pub legs: usize,
    /// legs with a knee
    pub jointed: usize,
    /// blocks per second at which the feet do not slide
    pub speed: f64,
    /// largest distance in pixels between a standing foot and its place on the ground
    pub slip: f64,
}

struct Leg {
    hip: usize,
    knee: Option<usize>,
    foot: Option<usize>,
    /// all bones of the leg
    all: Vec<usize>,
    /// lowest point at rest (middle of the sole)
    sole: Vec3,
    phase: f64,
}

/// Bone that carries the sole.
fn tip(l: &Leg) -> usize {
    l.foot.or(l.knee).unwrap_or(l.hip)
}

fn lowest(m: &Model, mats: &[Mat], bones: &[usize]) -> f64 {
    bones.iter().flat_map(|b| (0..m.bones[*b].cubes.len()).flat_map(|c| cube_corners(m, mats, *b, c)).collect::<Vec<_>>()).map(|p| p[1]).fold(f64::MAX, f64::min)
}

fn legs(m: &Model) -> anyhow::Result<Vec<Leg>> {
    let mats = bone_matrices(m, &Pose::new());
    let leggy = |i: usize| has(&m.bones[i].name, &LEG);
    let child = |i: usize| (0..m.bones.len()).find(|c| m.bones[*c].parent.as_deref() == Some(m.bones[i].name.as_str()) && !m.bones[*c].cubes.is_empty() && leggy(*c));
    let mut out = Vec::new();
    for hip in (0..m.bones.len()).filter(|i| leggy(*i) && !m.ancestors(&m.bones[*i].name).iter().any(|a| has(a, &LEG))) {
        let mut chain = vec![hip];
        while let Some(c) = child(*chain.last().unwrap()).filter(|_| chain.len() < 4) {
            chain.push(c);
        }
        let all: Vec<usize> = (0..m.bones.len()).filter(|i| *i == hip || m.ancestors(&m.bones[*i].name).contains(&m.bones[hip].name)).collect();
        let foot = chain.iter().skip(1).copied().find(|c| has(&m.bones[*c].name, &FOOT));
        let knee = chain.get(1).copied().filter(|c| Some(*c) != foot);
        let y = lowest(m, &mats, &all);
        if y == f64::MAX {
            continue;
        }
        // middle of everything that touches the floor
        let pts: Vec<Vec3> = all.iter().flat_map(|b| (0..m.bones[*b].cubes.len()).flat_map(|c| cube_corners(m, &mats, *b, c)).collect::<Vec<_>>()).filter(|p| p[1] < y + 0.3).collect();
        let mid = |a: usize| (pts.iter().map(|p| p[a]).fold(f64::MAX, f64::min) + pts.iter().map(|p| p[a]).fold(f64::MIN, f64::max)) * 0.5;
        out.push(Leg { hip, knee, foot, all, sole: [mid(0), y, mid(2)], phase: 0.0 });
    }
    anyhow::ensure!(!out.is_empty(), "keine Beine gefunden (Bone-Namen mit leg, bein, foot, fuss, paw, pfote, hoof oder huf)");
    // phases: two legs alternate; four walk hind right, front right, hind left, front left; more legs in two groups
    let mut order: Vec<usize> = (0..out.len()).collect();
    order.sort_by(|a, b| out[*a].sole[2].total_cmp(&out[*b].sole[2]));
    let n = out.len();
    for (rank, i) in order.into_iter().enumerate() {
        let left = out[i].sole[0] < 0.0;
        let pair = rank / 2;
        out[i].phase = match n {
            1 | 2 => if left { 0.5 } else { 0.0 },
            3 | 4 => (if pair == 0 { 0.25 } else { 0.0 }) + if left { 0.5 } else { 0.0 },
            _ => if left == (pair % 2 == 0) { 0.5 } else { 0.0 },
        };
    }
    Ok(out)
}

/// Rotation about x (degrees, Blockbench sign) that turns direction `a` into direction `b` in the y-z plane.
fn turn(a: [f64; 2], b: [f64; 2]) -> f64 {
    let d = (b[1].atan2(b[0]) - a[1].atan2(a[0])).to_degrees();
    (d + 180.0).rem_euclid(360.0) - 180.0
}

/// Path of the sole relative to its rest place at share `p` of the step: (z, height, standing).
fn path(p: f64, duty: f64, stride: f64, lift: f64) -> (f64, f64, bool) {
    let p = p.rem_euclid(1.0);
    if p < duty {
        (stride * (p / duty - 0.5), 0.0, true)
    } else {
        let q = (p - duty) / (1.0 - duty);
        // leaves and meets the ground at walking pace, so that nothing jerks
        let v = (1.0 - duty) / duty;
        let (h0, h1) = (q * (1.0 - q).powi(2), q * q * (q - 1.0));
        let s = 3.0 * q * q - 2.0 * q * q * q;
        (stride * (0.5 - s + v * (h0 + h1)), lift * (std::f64::consts::PI * q).sin().powf(1.3), false)
    }
}

fn track(bone: &str, channel: Channel, times: &[f64], v: Vec<Vec3>) -> Track {
    let keys = times.iter().zip(v).map(|(t, v)| Key { time: (t * 1e4).round() / 1e4, value: v.map(|x| (x * 1000.0).round() / 1000.0 + 0.0), ease: "linear".into(), line: None }).collect();
    Track { bone: bone.into(), channel, keys }
}

/// Writes (or replaces) the looping clip `name`. `amp` 1 = a calm step.
pub fn walk(m: &mut Model, name: &str, length: f64, amp: f64) -> anyhow::Result<Gait> {
    anyhow::ensure!(length > 0.05 && amp > 0.0 && amp <= 3.0, "Länge muss über 0.05 s und die Stärke zwischen 0 und 3 liegen");
    let legs = legs(m)?;
    let rest = bone_matrices(m, &Pose::new());
    let pivot = |i: usize| {
        let p = m.bones[i].parent.as_ref().and_then(|p| m.bone_index(p)).map_or(ident(), |p| rest[p]);
        apply(&p, m.bones[i].pivot)
    };
    let reach = legs.iter().map(|l| pivot(l.hip)[1] - l.sole[1]).fold(f64::MAX, f64::min).max(0.5);
    let duty = if legs.len() <= 2 { 0.56 } else { 0.64 };
    let stride = 2.0 * reach * (24.0 * amp).min(55.0).to_radians().sin();
    let lift = reach * 0.16 * amp.min(1.6);
    let jointed = legs.iter().filter(|l| l.knee.is_some()).count();
    let steps = ((length * 24.0).ceil() as usize).max(12);
    let times: Vec<f64> = (0..=steps).map(|i| length * i as f64 / steps as f64).collect();

    let find = |w: &[&str]| m.bones.iter().position(|b| has(&b.name, w) && !has(&b.name, &LEG));
    let body = find(&["body", "torso", "rumpf", "koerper"]);
    // how far the hips must sink so that the standing legs reach their place
    let sink = |t: f64| -> f64 {
        let d: Vec<f64> = legs.iter().filter_map(|l| { let (z, _, on) = path(t / length + l.phase, duty, stride, lift); on.then(|| reach - (reach * reach - z * z).max(0.0).sqrt()) }).collect();
        let mean = d.iter().sum::<f64>() / d.len().max(1) as f64;
        if jointed > 0 { mean * 0.5 + reach * 0.05 } else { mean }
    };

    let mut pose_at: Vec<Pose> = times.iter().map(|_| Pose::new()).collect();
    let set = |poses: &mut Vec<Pose>, bone: usize, f: &dyn Fn(f64) -> BonePose| {
        for (p, t) in poses.iter_mut().zip(&times) {
            p.insert(m.bones[bone].name.clone(), f(*t));
        }
    };
    let w = TAU / length;
    if let Some(b) = body {
        set(&mut pose_at, b, &|t| BonePose { pos: [0.0, -(sink(t) + sink(t - length / 24.0) + sink(t + length / 24.0)) / 3.0, 0.0], rot: [0.0, 1.5 * amp * (w * t).cos(), 1.0 * amp * (w * t).sin()], ..Default::default() });
    }
    for (i, b) in m.bones.iter().enumerate() {
        let sub = |w: &[&str]| b.parent.as_ref().is_some_and(|p| has(p, w));
        let s = if b.pivot[0] < 0.0 { -1.0 } else { 1.0 };
        if has(&b.name, &["head", "kopf"]) && !sub(&["head", "kopf"]) {
            set(&mut pose_at, i, &|t| BonePose { rot: [1.5 * amp * (2.0 * w * t).sin(), -1.5 * amp * (w * t).cos(), 0.0], ..Default::default() });
        } else if has(&b.name, &["tail", "schwanz"]) {
            let k = m.ancestors(&b.name).iter().filter(|a| has(a, &["tail", "schwanz"])).count() as f64;
            set(&mut pose_at, i, &|t| BonePose { rot: [0.0, 8.0 * amp * (w * t - k * 0.6).sin(), 0.0], ..Default::default() });
        } else if has(&b.name, &["arm"]) && !has(&b.name, &["armor", "wing"]) && !sub(&["arm"]) && legs.len() <= 2 {
            // each arm swings against the leg of its own side
            set(&mut pose_at, i, &|t| BonePose { rot: [-20.0 * amp * (w * t).cos() * s, 0.0, 0.0], ..Default::default() });
        }
    }

    let mut slip: f64 = 0.0;
    for (pose, t) in pose_at.iter_mut().zip(&times) {
        for l in &legs {
            let (dz, up, on) = path(t / length + l.phase, duty, stride, lift);
            let goal = [l.sole[0], l.sole[1] + up, l.sole[2] + dz];
            let name = |i: usize| m.bones[i].name.clone();
            let base = bone_matrices(m, pose);
            let parent = m.bones[l.hip].parent.as_ref().and_then(|p| m.bone_index(p)).map_or(ident(), |p| base[p]);
            let hip = apply(&parent, m.bones[l.hip].pivot);
            let hip0 = pivot(l.hip);
            // the ankle keeps its rest offset to the sole while the foot stays level
            let off = l.foot.map_or([0.0; 3], |f| { let a = pivot(f); [a[0] - l.sole[0], a[1] - l.sole[1], a[2] - l.sole[2]] });
            let end0 = [l.sole[1] + off[1], l.sole[2] + off[2]];
            let end = [goal[1] + off[1], goal[2] + off[2]];
            let h = [hip[1], hip[2]];
            let a_hip;
            let mut a_knee = 0.0;
            if let Some(k) = l.knee {
                let k0 = [pivot(k)[1], pivot(k)[2]];
                let h0 = [hip0[1], hip0[2]];
                let len = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).hypot(a[1] - b[1]);
                let (l1, l2) = (len(h0, k0).max(0.01), len(k0, end0).max(0.01));
                let d = len(h, end).clamp((l1 - l2).abs() + 0.01, l1 + l2 - 0.001);
                // bend the way the leg is already bent; straight legs bend forward (-z)
                let side0 = (end0[0] - h0[0]) * (k0[1] - h0[1]) - (end0[1] - h0[1]) * (k0[0] - h0[0]);
                let sgn = if side0.abs() > 0.05 * l1 * l2 { side0.signum() } else { 1.0 };
                let dir = [(end[0] - h[0]) / len(h, end).max(1e-6), (end[1] - h[1]) / len(h, end).max(1e-6)];
                let along = (l1 * l1 - l2 * l2 + d * d) / (2.0 * d);
                let out = (l1 * l1 - along * along).max(0.0).sqrt() * sgn;
                let kn = [h[0] + dir[0] * along - dir[1] * out, h[1] + dir[1] * along + dir[0] * out];
                let e = [h[0] + dir[0] * d, h[1] + dir[1] * d];
                a_hip = turn([k0[0] - h0[0], k0[1] - h0[1]], [kn[0] - h[0], kn[1] - h[1]]);
                a_knee = turn([end0[0] - k0[0], end0[1] - k0[1]], [e[0] - kn[0], e[1] - kn[1]]) - a_hip;
                a_knee = (a_knee + 180.0).rem_euclid(360.0) - 180.0;
                pose.insert(name(k), BonePose { rot: [a_knee, 0.0, 0.0], ..Default::default() });
            } else {
                a_hip = turn([end0[0] - hip0[1], end0[1] - hip0[2]], [end[0] - h[0], end[1] - h[1]]) ;
            }
            pose.insert(name(l.hip), BonePose { rot: [a_hip, 0.0, 0.0], ..Default::default() });
            if let Some(f) = l.foot {
                pose.insert(name(f), BonePose { rot: [-a_hip - a_knee, 0.0, 0.0], ..Default::default() });
            }
            // whatever is left (too short, tilted sole, slanted leg) is taken up at the hip
            let place = |pose: &Pose| -> Vec3 {
                let now = bone_matrices(m, pose);
                let back = inverse(&rest[tip(l)]);
                let s = apply(&now[tip(l)], apply(&back, l.sole));
                [goal[0] - s[0], goal[1] - lowest(m, &now, &l.all), goal[2] - s[2]]
            };
            let d = place(pose);
            pose.get_mut(&name(l.hip)).unwrap().pos = apply_dir(&inverse(&parent), d);
            if on {
                let e = place(pose);
                slip = slip.max(e[1].abs().max(e[2].abs()));
            }
        }
    }

    let mut names: Vec<String> = pose_at[0].keys().cloned().collect();
    names.sort_by_key(|n| m.bone_index(n));
    let mut tracks = Vec::new();
    for n in names {
        let get = |f: fn(&BonePose) -> Vec3| -> Vec<Vec3> { pose_at.iter().map(|p| f(&p[&n])).collect() };
        for (ch, v) in [(Channel::Rotation, get(|p| p.rot)), (Channel::Position, get(|p| p.pos))] {
            if v.iter().any(|x| x.iter().any(|c| c.abs() > 0.005)) {
                let mut tr = track(&n, ch, &times, v);
                tr.keys.last_mut().unwrap().value = tr.keys[0].value;
                tracks.push(tr);
            }
        }
    }
    let line = m.animations.iter().find(|a| a.name == name).and_then(|a| a.line);
    m.animations.retain(|a| a.name != name);
    m.animations.push(Animation { name: name.into(), length, loop_mode: LoopMode::Loop, tracks, sounds: vec![], events: vec![], json_key: None, line });
    Ok(Gait { legs: legs.len(), jointed, speed: stride / (duty * length) / 16.0, slip })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sole must stand still on a floor that moves back at the reported speed.
    fn planted(src: &str, soles: &[&str]) -> Gait {
        let mut m = crate::compile(src).unwrap();
        let g = walk(&mut m, "walk", 1.0, 1.0).unwrap();
        let rest = bone_matrices(&m, &Pose::new());
        let a = m.animations.iter().find(|a| a.name == "walk").unwrap();
        for s in soles {
            let i = m.bone_index(s).unwrap();
            let all = [i];
            let (mut standing, mut sum, mut prev): (usize, f64, Option<f64>) = (0, 0.0, None); // prev only while standing
            let mid = m.bones[i].cubes[0].clone();
            let foot = [mid.from[0] + mid.size[0] * 0.5, mid.from[1], mid.from[2] + mid.size[2] * 0.5];
            for k in 0..=240 {
                let t = k as f64 / 240.0;
                let mats = bone_matrices(&m, &crate::anim::pose_raw(a, t));
                let y = lowest(&m, &mats, &all);
                assert!(y > -0.12, "{s} steckt bei {t} s {y} px im Boden");
                let z = apply(&mats[i], apply(&inverse(&rest[i]), foot))[2];
                if let Some(p) = prev && y < 0.02 {
                    standing += 1;
                    sum += (z - p) * 240.0 / 16.0;
                    assert!(((z - p) * 240.0 / 16.0 - g.speed).abs() < g.speed * 0.35, "{s} rutscht bei {t}: {} statt {}", (z - p) * 15.0, g.speed);
                }
                prev = (y < 0.02).then_some(z);
            }
            assert!(standing > 100, "{s} steht nur {standing} von 240");
            assert!((sum / standing as f64 - g.speed).abs() < g.speed * 0.05);
        }
        assert!(g.slip < 0.02, "{}", g.slip);
        g
    }

    #[test]
    fn stiff_legs_stay_planted() {
        let g = planted(&crate::templates::instantiate("biped", "x").unwrap(), &["right_leg", "left_leg"]);
        assert_eq!((g.legs, g.jointed), (2, 0));
        let q = planted(&crate::templates::instantiate("quadruped", "x").unwrap(), &[]);
        assert_eq!(q.legs, 4);
    }

    #[test]
    fn knees_bend_and_feet_stay_level() {
        let src = "model x\ntexture 128x128\nbone body pivot 0 14 0\ncube t size 8 8 4 at 0 13 0\n\
            bone right_leg parent body pivot 2 14 0\ncube o size 3 8 3 at 2 7 0\n\
            bone right_shin parent right_leg pivot 2 7.5 0\ncube u size 2.8 7 2.8 at 2 1.5 0\n\
            bone right_foot parent right_shin pivot 2 2 0\ncube f size 3 2 5 at 2 0 -1\n\
            mirror right_leg -> left_leg\nmirror right_shin -> left_shin\nmirror right_foot -> left_foot\n";
        let g = planted(src, &["right_foot", "left_foot"]);
        assert_eq!((g.legs, g.jointed), (2, 2));
    }
}
