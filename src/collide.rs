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

pub fn check(m: &Model) -> Vec<Diag> {
    let mut d = Vec::new();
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

    for a in &m.animations {
        let steps = ((a.length * 20.0).ceil() as usize).clamp(16, 400);
        // worst moment per cube pair: (depth, time)
        let mut worst: Vec<(usize, usize, f64, f64)> = Vec::new();
        let mut ground: Option<(f64, f64, usize)> = None;
        for s in 0..=steps {
            let t = a.length * s as f64 / steps as f64;
            let now = boxes(m, &anim::pose_at(a, t));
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
    fn example_mob_has_no_clips() {
        let m = crate::compile(include_str!("../examples/test_mob.bf")).unwrap();
        let d = check(&m);
        assert!(d.is_empty(), "{d:#?}");
    }
}
