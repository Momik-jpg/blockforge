//! Collision check for animations: cubes of different bones that push into each other, and
//! parts that sink below the ground. Uses oriented boxes (separating axis test), so rotated
//! limbs are measured exactly. Overlaps that already exist in the rest pose are intentional
//! (e.g. a snout set into the head) and are ignored.

use crate::model::{Model, Vec3};
use crate::render::{bone_matrices, cube_corners, Pose};
use crate::{anim, validate::Diag, validate::Level};

/// Penetration (px) above which a clip is reported.
pub const CLIP_TOL: f64 = 1.0;
/// At a joint (one bone is an ancestor of the other) a limb turns around a pivot inside itself,
/// so its corners always dig a little into the parent – like every Minecraft shoulder.
pub const JOINT_TOL: f64 = 2.5;
/// How far (px) below y = 0 something may go before it counts as sinking into the ground.
pub const GROUND_TOL: f64 = 1.0;

struct Obb {
    c: Vec3,
    axes: [Vec3; 3],
    half: [f64; 3],
    min_y: f64,
    lo: Vec3,
    hi: Vec3,
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn len(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}

fn obb(k: &[Vec3; 8]) -> Obb {
    let mut c = [0.0; 3];
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in k {
        for i in 0..3 {
            c[i] += p[i] / 8.0;
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    let e = [sub(k[1], k[0]), sub(k[2], k[0]), sub(k[4], k[0])];
    let mut axes = [[0.0; 3]; 3];
    let mut half = [0.0; 3];
    for i in 0..3 {
        let l = len(e[i]);
        half[i] = l / 2.0;
        axes[i] = if l > 1e-9 { [e[i][0] / l, e[i][1] / l, e[i][2] / l] } else { [0.0; 3] };
    }
    Obb { c, axes, half, min_y: lo[1], lo, hi }
}


/// A hidden corner may come this far (px) out of the body before it counts as visible.
pub const POKE_TOL: f64 = 0.5;

/// A visible gap: a corner of a contact face is more than this far (px) away from the parent part.
pub const GAP_TOL: f64 = 0.5;

/// Distance (px) from a point to the outside of a box (0 when inside).
fn dist_out(o: &Obb, p: Vec3) -> f64 {
    let d = sub(p, o.c);
    let mut s = 0.0;
    for k in 0..3 {
        let e = (dot(d, o.axes[k]).abs() - o.half[k]).max(0.0);
        s += e * e;
    }
    s.sqrt()
}

/// (bone, cube, corners, box) for every cube in a pose.
fn parts(m: &Model, pose: &Pose) -> Vec<(usize, usize, [Vec3; 8], Obb)> {
    let mats = bone_matrices(m, pose);
    let mut out = Vec::new();
    for (bi, b) in m.bones.iter().enumerate() {
        for ci in 0..b.cubes.len() {
            let k = cube_corners(m, &mats, bi, ci);
            out.push((bi, ci, k, obb(&k)));
        }
    }
    out
}

/// Contact faces: (child part, parent part, the 4 corner indices of the child face that lies flat
/// on the parent part) in the layout as written (bone rest rotations left out). These must stay shut.
fn joints(m: &Model) -> Vec<(usize, usize, [usize; 4])> {
    let mut flat = m.clone();
    for b in &mut flat.bones {
        b.rotation = [0.0; 3];
    }
    let ps = parts(&flat, &Pose::new());
    let mut out = Vec::new();
    for (i, a) in ps.iter().enumerate() {
        let Some(parent) = m.bones[a.0].parent.as_ref().and_then(|p| m.bone_index(p)) else { continue };
        for (j, b) in ps.iter().enumerate() {
            if b.0 != parent {
                continue;
            }
            // a joint seam is the face the bone turns around: its pivot lies on that face
            // (tail root, top of a leg). Limbs that only lie next to the body are free to swing away.
            let pivot = m.bones[a.0].pivot;
            for (_, face) in crate::render::FACES {
                if !face.iter().all(|&k| dist_out(&b.3, a.2[k]) <= 0.05) {
                    continue;
                }
                let c = [a.2[face[0]], a.2[face[1]], a.2[face[3]]];
                let n = cross(sub(c[1], c[0]), sub(c[2], c[0]));
                let l = len(n);
                if l < 1e-9 || (dot(sub(pivot, c[0]), n) / l).abs() > 1.0 {
                    continue;
                }
                out.push((i, j, face));
            }
        }
    }
    out
}

/// Widest opening (px) of a contact face against its parent part in a pose.
fn opening(ps: &[(usize, usize, [Vec3; 8], Obb)], i: usize, j: usize, face: [usize; 4]) -> f64 {
    face.iter().map(|&k| dist_out(&ps[j].3, ps[i].2[k])).fold(0.0, f64::max)
}

/// Corners that are hidden inside the body at rest: (part, corner, the ancestor parts that hide it).
fn hidden_corners(m: &Model, rest: &[(usize, usize, [Vec3; 8], Obb)]) -> Vec<(usize, usize, Vec<usize>)> {
    let mut out = Vec::new();
    for (i, p) in rest.iter().enumerate() {
        let anc: Vec<usize> = m
            .ancestors(&m.bones[p.0].name)
            .iter()
            .filter_map(|a| m.bone_index(a))
            .collect();
        let hosts: Vec<usize> = rest.iter().enumerate().filter(|(_, q)| anc.contains(&q.0)).map(|(j, _)| j).collect();
        for k in 0..8 {
            // inside with a margin, so corners that only touch the surface don't count
            let inside: Vec<usize> = hosts.iter().copied().filter(|&j| dist_out(&grow(&rest[j].3, -0.25), p.2[k]) == 0.0).collect();
            if !inside.is_empty() {
                out.push((i, k, hosts.clone()));
            }
        }
    }
    out
}

fn grow(o: &Obb, m: f64) -> Obb {
    Obb {
        c: o.c,
        axes: o.axes,
        half: [(o.half[0] + m).max(0.0), (o.half[1] + m).max(0.0), (o.half[2] + m).max(0.0)],
        min_y: o.min_y - m,
        lo: [o.lo[0] - m, o.lo[1] - m, o.lo[2] - m],
        hi: [o.hi[0] + m, o.hi[1] + m, o.hi[2] + m],
    }
}

/// How far a hidden corner sticks out of every body part that could hide it.
fn poke(ps: &[(usize, usize, [Vec3; 8], Obb)], i: usize, k: usize, hosts: &[usize]) -> f64 {
    hosts.iter().map(|&j| dist_out(&ps[j].3, ps[i].2[k])).fold(f64::MAX, f64::min)
}

/// Joints that are shut in the layout but open in the rest pose (a bone rotation lifts a part off).
pub fn rest_gaps(m: &Model) -> Vec<Diag> {
    let rest = parts(m, &Pose::new());
    let mut d = Vec::new();
    let mut seen: Vec<usize> = Vec::new();
    for (i, j, face) in joints(m) {
        let open = opening(&rest, i, j, face);
        if open > GAP_TOL && !seen.contains(&rest[i].0) {
            seen.push(rest[i].0);
            let b = &m.bones[rest[i].0];
            d.push(Diag {
                level: Level::Warn,
                line: b.line,
                code: "gap",
                msg: format!(
                    "Lücke am Gelenk: {}.{} steht {:.1} px von {} ab, weil «{}» gedreht ist. Würfel 1–2 px in den Eltern-Teil hineinziehen oder den Pivot an die Kante legen.",
                    b.name,
                    b.cubes[rest[i].1].name,
                    open,
                    m.bones[rest[j].0].name,
                    b.name
                ),
            });
        }
    }
    d
}

/// Depth of overlap (px) between two boxes, or None if they don't overlap.
fn penetration(a: &Obb, b: &Obb) -> Option<f64> {
    for i in 0..3 {
        if a.hi[i] <= b.lo[i] || b.hi[i] <= a.lo[i] {
            return None; // quick AABB reject
        }
    }
    let mut axes: Vec<Vec3> = Vec::with_capacity(15);
    axes.extend(a.axes);
    axes.extend(b.axes);
    for x in a.axes {
        for y in b.axes {
            axes.push(cross(x, y));
        }
    }
    let d = sub(b.c, a.c);
    let mut min = f64::MAX;
    for ax in axes {
        let l = len(ax);
        if l < 1e-6 {
            continue;
        }
        let ax = [ax[0] / l, ax[1] / l, ax[2] / l];
        let ra: f64 = (0..3).map(|i| a.half[i] * dot(a.axes[i], ax).abs()).sum();
        let rb: f64 = (0..3).map(|i| b.half[i] * dot(b.axes[i], ax).abs()).sum();
        let overlap = ra + rb - dot(d, ax).abs();
        if overlap <= 0.0 {
            return None;
        }
        min = min.min(overlap);
    }
    Some(min)
}

/// (bone index, cube index, box) for every cube in a pose.
fn boxes(m: &Model, pose: &Pose) -> Vec<(usize, usize, Obb)> {
    let mats = bone_matrices(m, pose);
    let mut out = Vec::new();
    for (bi, b) in m.bones.iter().enumerate() {
        for ci in 0..b.cubes.len() {
            out.push((bi, ci, obb(&cube_corners(m, &mats, bi, ci))));
        }
    }
    out
}

/// Distance (px) between two axis-aligned bounding boxes, 0 when they touch.
fn aabb_gap(a: &Obb, b: &Obb) -> f64 {
    let g: Vec<f64> = (0..3).map(|i| (a.lo[i] - b.hi[i]).max(b.lo[i] - a.hi[i]).max(0.0)).collect();
    (g[0] * g[0] + g[1] * g[1] + g[2] * g[2]).sqrt()
}

/// Parts that touch nothing else in the rest pose: they float next to the body in game. Cubes
/// that touch or overlap (with 0.3 px tolerance) form groups; every group apart from the largest
/// is reported.
pub fn detached(m: &Model) -> Vec<Diag> {
    const TOUCH: f64 = 0.3;
    let ps = boxes(m, &Pose::new());
    let n = ps.len();
    if n < 2 {
        return Vec::new();
    }
    let mut group: Vec<usize> = (0..n).collect();
    fn root(g: &mut [usize], mut i: usize) -> usize {
        while g[i] != i {
            g[i] = g[g[i]];
            i = g[i];
        }
        i
    }
    for i in 0..n {
        let gi = grow(&ps[i].2, TOUCH);
        for j in i + 1..n {
            if penetration(&gi, &ps[j].2).is_some() {
                let (a, b) = (root(&mut group, i), root(&mut group, j));
                group[a] = b;
            }
        }
    }
    let roots: Vec<usize> = (0..n).map(|i| root(&mut group, i)).collect();
    let mut sizes: Vec<(usize, usize)> = Vec::new(); // (root, cube count)
    for r in &roots {
        match sizes.iter_mut().find(|(x, _)| x == r) {
            Some((_, c)) => *c += 1,
            None => sizes.push((*r, 1)),
        }
    }
    if sizes.len() < 2 {
        return Vec::new();
    }
    // the largest group is the body; on a tie, the one with the first cube (usually the root bone)
    let main = sizes.iter().max_by_key(|(r, c)| (*c, roots[0] == *r)).unwrap().0;
    let name = |i: usize| format!("{}.{}", m.bones[ps[i].0].name, m.bones[ps[i].0].cubes[ps[i].1].name);
    let mut d = Vec::new();
    for (r, _) in sizes.iter().filter(|(r, _)| *r != main) {
        let members: Vec<usize> = (0..n).filter(|i| roots[*i] == *r).collect();
        let gap = members
            .iter()
            .flat_map(|&i| (0..n).filter(|j| roots[*j] == main).map(move |j| (i, j)))
            .map(|(i, j)| aabb_gap(&ps[i].2, &ps[j].2))
            .fold(f64::MAX, f64::min);
        let mut names: Vec<String> = members.iter().take(3).map(|&i| name(i)).collect();
        if members.len() > 3 {
            names.push(format!("und {} weitere", members.len() - 3));
        }
        d.push(Diag {
            level: Level::Warn,
            line: m.bones[ps[members[0]].0].line,
            code: "detached",
            msg: format!(
                "{} berührt den Rest des Modells nicht (Abstand etwa {:.1} px): im Spiel schwebt das Teil. Würfel verschieben, bis er 1 px in einen Nachbarn ragt, oder vergrössern.",
                names.join(", "),
                if gap == f64::MAX { 0.0 } else { gap }
            ),
        });
    }
    d
}

/// Jumps in a clip: a loop whose end does not meet its start, and single frames in which a part
/// leaps although it hardly moves before and after. Intended jumps (`ease step`) and scaling
/// (sparks, flames) are left out.
fn smoothness(m: &Model) -> Vec<Diag> {
    const FPS: f64 = 30.0;
    let mut d = Vec::new();
    for a in &m.animations {
        let mut a = a.clone();
        a.tracks.retain(|t| t.channel != crate::model::Channel::Scale && t.keys.iter().all(|k| k.ease != "step"));
        if a.tracks.is_empty() || a.length <= 0.0 {
            continue;
        }
        // farthest corner movement per bone between two poses
        let corners = |t: f64| -> Vec<Vec<Vec3>> {
            let mats = bone_matrices(m, &anim::pose_raw(&a, t));
            m.bones.iter().enumerate().map(|(bi, b)| (0..b.cubes.len()).flat_map(|ci| cube_corners(m, &mats, bi, ci)).collect()).collect()
        };
        let moved = |p: &[Vec<Vec3>], q: &[Vec<Vec3>]| -> Vec<f64> {
            p.iter().zip(q).map(|(x, y)| x.iter().zip(y).map(|(u, v)| len(sub(*u, *v))).fold(0.0, f64::max)).collect()
        };
        let top = |v: &[f64]| v.iter().copied().enumerate().max_by(|x, y| x.1.total_cmp(&y.1));
        if a.loop_mode == crate::model::LoopMode::Loop {
            if let Some((bi, px)) = top(&moved(&corners(0.0), &corners(a.length))).filter(|x| x.1 > 0.25) {
                d.push(Diag {
                    level: Level::Warn,
                    line: a.line,
                    code: "anim-loop",
                    msg: format!("Animation «{}»: Ende und Anfang passen nicht zusammen, {} springt {px:.1} px. Das letzte Schlüsselbild gleich wie das erste setzen.", a.name, m.bones[bi].name),
                });
            }
        }
        let n = ((a.length * FPS).round() as usize).clamp(4, 1200);
        let mut prev = corners(0.0);
        let steps: Vec<Vec<f64>> = (1..=n)
            .map(|i| {
                let now = corners(a.length * i as f64 / n as f64);
                let v = moved(&prev, &now);
                prev = now;
                v
            })
            .collect();
        let mut worst: Option<(f64, usize, usize)> = None;
        for i in 1..n.saturating_sub(1) {
            for (bi, s) in steps[i].iter().enumerate() {
                if *s > 2.0 && *s > 5.0 * steps[i - 1][bi].max(steps[i + 1][bi]) && worst.is_none_or(|w| *s > w.0) {
                    worst = Some((*s, i, bi));
                }
            }
        }
        if let Some((px, i, bi)) = worst {
            d.push(Diag {
                level: Level::Warn,
                line: a.line,
                code: "anim-jump",
                msg: format!("Animation «{}» bei {:.2} s: {} springt in einem Bild {px:.1} px. Ein Schlüsselbild dazwischen setzen oder «ease step», falls gewollt.", a.name, a.length * i as f64 / n as f64, m.bones[bi].name),
            });
        }
    }
    d
}

pub fn check(m: &Model) -> Vec<Diag> {
    let mut d = rest_gaps(m);
    d.extend(detached(m));
    d.extend(coplanar(m));
    d.extend(joint_flush(m));
    if m.animations.is_empty() {
        return d;
    }
    let rest = boxes(m, &Pose::new());
    let n = rest.len();
    // pairs that already overlap at rest are left alone
    let mut allowed = vec![false; n * n];
    for i in 0..n {
        for j in i + 1..n {
            if rest[i].0 != rest[j].0 && penetration(&rest[i].2, &rest[j].2).is_some_and(|p| p > 0.01) {
                allowed[i * n + j] = true;
            }
        }
    }
    let stands = rest.iter().all(|r| r.2.min_y >= -0.01);
    // tolerance per bone pair: larger at joints
    let nb = m.bones.len();
    let mut tol = vec![CLIP_TOL; nb * nb];
    for (bi, b) in m.bones.iter().enumerate() {
        for a in m.ancestors(&b.name) {
            if let Some(ai) = m.bone_index(&a) {
                tol[bi * nb + ai] = JOINT_TOL;
                tol[ai * nb + bi] = JOINT_TOL;
            }
        }
    }
    let name = |i: usize| {
        let (bi, ci, _) = &rest[i];
        format!("{}.{}", m.bones[*bi].name, m.bones[*bi].cubes[*ci].name)
    };

    d.extend(smoothness(m));
    let joint_faces = joints(m);
    let rest_parts = parts(m, &Pose::new());
    let hidden = hidden_corners(m, &rest_parts);
    for a in &m.animations {
        let steps = ((a.length * 20.0).ceil() as usize).clamp(16, 400);
        let mut gap_at: Option<(f64, usize, usize)> = None;
        let mut poke_at: Option<(f64, f64, usize)> = None; // (px, time, part)
        // worst moment per cube pair: (depth, time)
        let mut worst: Vec<(usize, usize, f64, f64)> = Vec::new();
        let mut ground: Option<(f64, f64, usize)> = None;
        for s in 0..=steps {
            let t = a.length * s as f64 / steps as f64;
            let now = boxes(m, &anim::pose_at(a, t));
            let pnow = parts(m, &anim::pose_at(a, t));
            for (i, k, hosts) in &hidden {
                let out = poke(&pnow, *i, *k, hosts);
                if out > POKE_TOL && poke_at.is_none_or(|p| out > p.0) {
                    poke_at = Some((out, t, *i));
                }
            }
            if gap_at.is_none() && !joint_faces.is_empty() {
                for &(i, j, face) in &joint_faces {
                    // only joints that are shut at rest, so this and rest_gaps don't double up;
                    // at a joint the limb turns around a pivot, so allow the joint tolerance
                    if opening(&rest_parts, i, j, face) <= GAP_TOL && opening(&pnow, i, j, face) > JOINT_TOL {
                        gap_at = Some((t, i, j));
                        break;
                    }
                }
            }
            for i in 0..n {
                if stands {
                    let below = -now[i].2.min_y;
                    if below > GROUND_TOL && ground.is_none_or(|g| below > g.0) {
                        ground = Some((below, t, i));
                    }
                }
                for j in i + 1..n {
                    if now[i].0 == now[j].0 || allowed[i * n + j] {
                        continue;
                    }
                    if let Some(p) = penetration(&now[i].2, &now[j].2) {
                        if p > tol[now[i].0 * nb + now[j].0] {
                            match worst.iter_mut().find(|w| w.0 == i && w.1 == j) {
                                Some(w) if p > w.2 => {
                                    w.2 = p;
                                    w.3 = t;
                                }
                                Some(_) => {}
                                None => worst.push((i, j, p, t)),
                            }
                        }
                    }
                }
            }
        }
        worst.sort_by(|x, y| y.2.total_cmp(&x.2));
        const MAX: usize = 5;
        for (i, j, p, t) in worst.iter().take(MAX) {
            d.push(Diag {
                level: Level::Warn,
                line: a.line,
                code: "anim-clip",
                msg: format!(
                    "Animation «{}» bei {:.2} s: {} steckt {:.1} px in {}",
                    a.name,
                    t,
                    name(*i),
                    p,
                    name(*j)
                ),
            });
        }
        if worst.len() > MAX {
            d.push(Diag {
                level: Level::Warn,
                line: a.line,
                code: "anim-clip",
                msg: format!("Animation «{}»: noch {} weitere Überschneidungen", a.name, worst.len() - MAX),
            });
        }
        if let Some((out, t, i)) = poke_at {
            let b = &m.bones[rest_parts[i].0];
            d.push(Diag {
                level: Level::Warn,
                line: a.line,
                code: "anim-poke",
                msg: format!(
                    "Animation «{}» bei {:.2} s: eine versteckte Ecke von {}.{} sticht {:.1} px aus dem Körper. Den Teil tiefer in den Körper stecken, schmaler machen, den Pivot tiefer setzen oder den Winkel verkleinern.",
                    a.name, t, b.name, b.cubes[rest_parts[i].1].name, out
                ),
            });
        }
        if let Some((t, i, j)) = gap_at {
            d.push(Diag {
                level: Level::Warn,
                line: a.line,
                code: "anim-gap",
                msg: format!(
                    "Animation «{}» bei {:.2} s: zwischen {} und {} öffnet sich eine Lücke",
                    a.name,
                    t,
                    name(i),
                    m.bones[rest[j].0].name
                ),
            });
        }
        if let Some((below, t, i)) = ground {
            d.push(Diag {
                level: Level::Warn,
                line: a.line,
                code: "anim-ground",
                msg: format!("Animation «{}» bei {:.2} s: {} geht {:.1} px unter den Boden", a.name, t, name(i), below),
            });
        }
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = "texture 64x64\nbone body pivot 0 12 0\ncube torso size 8 12 4 at 0 12 0\n\
        bone arm parent body pivot 6 22 0\ncube a size 4 12 4 on body.torso +x align top\n\
        bone leg parent body pivot 0 12 0\ncube l size 4 12 4 below body.torso\n";

    fn codes(extra: &str) -> Vec<String> {
        let m = crate::compile(&format!("{BODY}{extra}")).unwrap();
        check(&m).iter().map(|d| format!("{} {}", d.code, d.msg)).collect()
    }

    #[test]
    fn forward_swing_is_fine() {
        assert!(codes("anim walk length 1 loop\nswing arm rot x 40\n").is_empty());
    }

    #[test]
    fn arm_swinging_into_body_is_found() {
        let c = codes("anim flap length 1\nkey arm rot 0 0 0 0\nkey arm rot 0.5 0 0 -40\nkey arm rot 1 0 0 0\n");
        assert!(c.iter().any(|x| x.starts_with("anim-clip") && x.contains("arm.a") && x.contains("body.torso")), "{c:?}");
    }

    #[test]
    fn sinking_into_ground_is_found() {
        let c = codes("anim sit length 1 hold\nkey body pos 0 0 0 0\nkey body pos 1 0 -4 0\n");
        assert!(c.iter().any(|x| x.starts_with("anim-ground")), "{c:?}");
    }

    #[test]
    fn rest_overlap_is_allowed() {
        // snout set 1 px into the head at rest: not a clip
        let c = codes("bone head parent body pivot 0 24 0\ncube skull size 8 8 8 above body.torso\ncube snout size 4 3 3 from -2 24 -5\n\
                       bone hat parent head pivot 0 32 0\ncube h size 6 2 6 from -3 31 -3\nanim nod length 1\nkey head rot 0 0 0 0\nkey head rot 1 10 0 0\n");
        assert!(c.iter().all(|x| !x.contains("hat.h")), "{c:?}");
    }

    #[test]
    fn tail_rotated_off_the_body_is_a_gap() {
        // the Living Fox v1 bug: tail pivot in the middle of its root face, rotated 20°
        let src = "bone body pivot 0 9 0
cube torso size 6 6 11 from -3 6 -5.5
                   bone tail parent body pivot 0 10 5.5 rotate 20 0 0
cube tail size 4 4 8 from -2 8 5.5
";
        let m = crate::compile(src).unwrap();
        assert!(check(&m).iter().any(|d| d.code == "gap"), "{:#?}", check(&m));
        // embedded 1.5 px into the body: closed
        let ok = src.replace("from -2 8 5.5", "from -2 8 4");
        assert!(!check(&crate::compile(&ok).unwrap()).iter().any(|d| d.code == "gap"));
    }

    #[test]
    fn hidden_leg_top_poking_out_is_found() {
        // thigh top hidden in a short hip block; swinging 40° pushes its upper corner out the front
        let src = "bone hips pivot 0 8 0
cube h size 6 4 4 from -3 6 -2
                   bone leg parent hips pivot 1.5 7.5 0
cube t size 2 6.5 3.5 from 0.5 3 -1.75
                   anim walk length 1 loop
swing leg rot x 40
";
        let c: Vec<String> = check(&crate::compile(src).unwrap()).iter().map(|d| d.code.to_string()).collect();
        assert!(c.contains(&"anim-poke".to_string()), "{c:?}");
        let calm = src.replace("rot x 40", "rot x 5");
        let c: Vec<String> = check(&crate::compile(&calm).unwrap()).iter().map(|d| d.code.to_string()).collect();
        assert!(!c.contains(&"anim-poke".to_string()), "{c:?}");
    }

    #[test]
    fn flush_joint_of_rotated_child_leaves_a_seam() {
        let m = crate::compile("bone hips
cube h size 6 6 5 from -3 6 0
cube collar size 4 3 1 from -2 8 5
bone tail parent hips pivot 0 9.5 5.5 rotate 30 0 0
cube t size 4 3 4 from -2 8 5").unwrap();
        assert!(joint_flush(&m).iter().any(|d| d.code == "joint-flush"), "{:#?}", joint_flush(&m));
        let ok = crate::compile("bone hips
cube h size 6 6 5 from -3 6 0
cube collar size 4.5 3.5 1 from -2.25 7.75 5
bone tail parent hips pivot 0 9.5 5.5 rotate 30 0 0
cube t size 4 3 4 from -2 8 5").unwrap();
        assert!(joint_flush(&ok).is_empty(), "{:#?}", joint_flush(&ok));
    }
    #[test]
    fn flush_side_faces_flicker() {
        let m = crate::compile("bone body
cube c size 6 6 6 from -3 6 -3
bone leg parent body
cube u size 2 6 2 from 1 2 -1").unwrap();
        assert!(coplanar(&m).iter().any(|d| d.msg.contains("+x")), "{:#?}", coplanar(&m));
        let ok = crate::compile("bone body
cube c size 6 6 6 from -3 6 -3
bone leg parent body
cube u size 2 6 2 from 0.75 2 -1").unwrap();
        assert!(coplanar(&ok).is_empty());
    }

    #[test]
    fn example_mob_has_no_clips() {
        let m = crate::compile(include_str!("../examples/test_mob.bf")).unwrap();
        let d = check(&m);
        assert!(d.is_empty(), "{d:#?}");
    }

    #[test]
    fn floating_part_is_reported() {
        let src = "model t\nbone body pivot 0 0 0\ncube a size 4 4 4 at 0 0 0\nbone tail parent body pivot 0 2 2\ncube b size 2 2 4 from -1 1 4\n";
        let d = detached(&crate::compile(src).unwrap());
        assert_eq!(d.len(), 1, "{d:#?}");
        assert!(d[0].msg.starts_with("tail.b") && d[0].msg.contains("2.0 px"), "{}", d[0].msg);
        // touching (or 0.2 px apart) is fine
        let ok = src.replace("from -1 1 4", "from -1 1 2.2");
        assert!(detached(&crate::compile(&ok).unwrap()).is_empty());
    }
}

/// Faces of two different cubes that lie in the same plane, look the same way and overlap:
/// Minecraft draws both and they flicker (z-fighting). Checked in the rest pose for cubes that are
/// axis-aligned there.
pub fn coplanar(m: &Model) -> Vec<Diag> {
    const EPS: f64 = 0.01;
    let ps = parts(m, &Pose::new());
    let aligned = |o: &Obb| {
        o.axes.iter().all(|a| a.iter().filter(|v| v.abs() > 1e-6).count() <= 1)
    };
    let name = |i: usize| format!("{}.{}", m.bones[ps[i].0].name, m.bones[ps[i].0].cubes[ps[i].1].name);
    let side = ["x", "y", "z"];
    let mut d = Vec::new();
    for i in 0..ps.len() {
        if !aligned(&ps[i].3) {
            continue;
        }
        for j in i + 1..ps.len() {
            if !aligned(&ps[j].3) {
                continue;
            }
            let (a, b) = (&ps[i].3, &ps[j].3);
            for ax in 0..3 {
                let (o1, o2) = ((ax + 1) % 3, (ax + 2) % 3);
                let overlap = |k: usize| (a.hi[k].min(b.hi[k]) - a.lo[k].max(b.lo[k])).max(0.0);
                let area = overlap(o1) * overlap(o2);
                if area < 0.25 {
                    continue;
                }
                let same_max = (a.hi[ax] - b.hi[ax]).abs() < EPS;
                let same_min = (a.lo[ax] - b.lo[ax]).abs() < EPS;
                if same_max || same_min {
                    let dir = if same_max { "+" } else { "-" };
                    d.push(Diag {
                        level: Level::Warn,
                        line: m.bones[ps[j].0].line,
                        code: "coplanar",
                        msg: format!(
                            "{} und {} haben eine Fläche in derselben Ebene ({dir}{}): im Spiel flackert das. Einen der Würfel 0.25 px verschieben oder schmaler machen.",
                            name(i),
                            name(j),
                            side[ax]
                        ),
                    });
                    break;
                }
            }
        }
    }
    d
}

/// A child bone that is rotated against its parent, with a cube whose side faces lie in the same
/// planes as the parent cube it plugs into (same width or height there): after the rotation the
/// faces cut through each other and leave a thin visible seam. Checked in the bones' own space
/// before rotation. Fix: make one of the two at least 0.5 px wider.
pub fn joint_flush(m: &Model) -> Vec<Diag> {
    const EPS: f64 = 0.01;
    let mut d = Vec::new();
    let side = ["x", "y", "z"];
    for b in &m.bones {
        if b.rotation.iter().all(|r| r.abs() < 1e-6) {
            continue;
        }
        let Some(parent) = b.parent.as_ref().and_then(|p| m.bones.iter().find(|x| &x.name == p)) else { continue };
        for cb in b.cubes.iter().filter(|c| c.rotation.iter().all(|r| r.abs() < 1e-6)) {
            let (blo, bhi) = (cb.from, [cb.from[0] + cb.size[0], cb.from[1] + cb.size[1], cb.from[2] + cb.size[2]]);
            for cp in parent.cubes.iter().filter(|c| c.rotation.iter().all(|r| r.abs() < 1e-6)) {
                let (plo, phi) = (cp.from, [cp.from[0] + cp.size[0], cp.from[1] + cp.size[1], cp.from[2] + cp.size[2]]);
                // the two cubes must actually overlap (the child plugs into the parent)
                if (0..3).any(|k| bhi[k].min(phi[k]) - blo[k].max(plo[k]) <= EPS) {
                    continue;
                }
                // the direction the child sticks out of the parent (its length); its end caps don't count
                let out = |k: usize| (bhi[k] - phi[k]).max(0.0) + (plo[k] - blo[k]).max(0.0);
                let len_axis = (0..3).max_by(|&a, &b| out(a).total_cmp(&out(b))).unwrap_or(2);
                let flush = (0..3).filter(|&k| k != len_axis).find(|&k| {
                    let (o1, o2) = ((k + 1) % 3, (k + 2) % 3);
                    let same = (blo[k] - plo[k]).abs() < EPS || (bhi[k] - phi[k]).abs() < EPS;
                    // only side planes that run along the joint, not the end caps
                    same && bhi[o1].min(phi[o1]) - blo[o1].max(plo[o1]) > EPS && bhi[o2].min(phi[o2]) - blo[o2].max(plo[o2]) > EPS
                });
                if let Some(k) = flush {
                    d.push(Diag {
                        level: Level::Warn,
                        line: b.line,
                        code: "joint-flush",
                        msg: format!(
                            "{}.{} und {}.{} sind am Gelenk gleich breit ({}): weil {} gedreht ist, schneiden sich ihre Flächen und im Spiel bleibt eine feine Linie. Einen der beiden mindestens 0.5 px breiter machen.",
                            b.name, cb.name, parent.name, cp.name, side[k], b.name
                        ),
                    });
                }
            }
        }
    }
    d
}