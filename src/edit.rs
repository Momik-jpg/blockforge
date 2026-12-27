//! Editing by command, like Blockbench's transform tools and the "Optimize" plugin:
//! move, scale, rename, delete, reparent, set rotation, put on the ground; remove hidden cubes
//! and faces; texture colour variants and resizing.

use std::collections::HashSet;

use crate::foreign::box_rects;
use crate::geom;
use crate::model::{Channel, FaceUv, Model, Uv, Vec3};
use crate::render::Pose;
use crate::texture::Texture;

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// Moves the whole model.
pub fn translate(m: &mut Model, d: Vec3) {
    for b in &mut m.bones {
        b.pivot = add(b.pivot, d);
        for c in &mut b.cubes {
            c.from = add(c.from, d);
            c.pivot = c.pivot.map(|p| add(p, d));
        }
        for l in &mut b.locators {
            l.offset = add(l.offset, d);
        }
    }
}

/// Converts Box UV to per-face UV with the same texels (needed before scaling or face culling).
pub fn box_to_faces(m: &mut Model) -> usize {
    let mut n = 0;
    for b in &mut m.bones {
        for c in &mut b.cubes {
            if let Uv::Box([u, v]) = c.uv {
                let list = box_rects(u, v, c.size, c.mirror)
                    .into_iter()
                    .map(|(name, r)| {
                        let (uv, size) = if name == "up" || name == "down" {
                            ([r[2], r[3]], [r[0] - r[2], r[1] - r[3]])
                        } else {
                            ([r[0], r[1]], [r[2] - r[0], r[3] - r[1]])
                        };
                        FaceUv { name: name.into(), uv, size, rotation: 0 }
                    })
                    .collect();
                c.uv = Uv::PerFace(list);
                c.mirror = false;
                n += 1;
            }
        }
    }
    n
}

/// Scales the model around `origin`; textures stay, so texels get bigger or smaller.
pub fn scale(m: &mut Model, k: f64, origin: Vec3) {
    box_to_faces(m);
    let s = |p: Vec3| [origin[0] + (p[0] - origin[0]) * k, origin[1] + (p[1] - origin[1]) * k, origin[2] + (p[2] - origin[2]) * k];
    for b in &mut m.bones {
        b.pivot = s(b.pivot);
        for c in &mut b.cubes {
            c.from = s(c.from);
            c.size = c.size.map(|x| x * k);
            c.inflate *= k;
            c.pivot = c.pivot.map(s);
        }
        for l in &mut b.locators {
            l.offset = s(l.offset);
        }
    }
    for a in &mut m.animations {
        for t in &mut a.tracks {
            if t.channel == Channel::Position {
                for key in &mut t.keys {
                    key.value = key.value.map(|x| x * k);
                }
            }
        }
    }
}

pub fn rename_bone(m: &mut Model, old: &str, new: &str) -> anyhow::Result<()> {
    if m.bone(old).is_none() {
        anyhow::bail!("Bone «{old}» gibt es nicht");
    }
    if m.bone(new).is_some() {
        anyhow::bail!("Bone «{new}» gibt es schon");
    }
    for b in &mut m.bones {
        if b.name == old {
            b.name = new.into();
        }
        if b.parent.as_deref() == Some(old) {
            b.parent = Some(new.into());
        }
    }
    for a in &mut m.animations {
        for t in &mut a.tracks {
            if t.bone == old {
                t.bone = new.into();
            }
        }
    }
    Ok(())
}

/// Removes a bone (or every bone that fits a pattern like `figur*`) with everything below it. Returns the removed bone names.
pub fn delete_bone(m: &mut Model, name: &str) -> anyhow::Result<Vec<String>> {
    let fits = |n: &str| crate::material::glob(name, n);
    if !m.bones.iter().any(|b| fits(&b.name)) {
        anyhow::bail!("Bone «{name}» gibt es nicht");
    }
    let gone: Vec<String> = m.bones.iter().filter(|b| fits(&b.name) || m.ancestors(&b.name).iter().any(|a| fits(a))).map(|b| b.name.clone()).collect();
    m.bones.retain(|b| !gone.contains(&b.name));
    for a in &mut m.animations {
        a.tracks.retain(|t| !gone.contains(&t.bone));
    }
    Ok(gone)
}

pub fn reparent(m: &mut Model, bone: &str, parent: Option<&str>) -> anyhow::Result<()> {
    if m.bone(bone).is_none() {
        anyhow::bail!("Bone «{bone}» gibt es nicht");
    }
    if let Some(p) = parent {
        if m.bone(p).is_none() {
            anyhow::bail!("Bone «{p}» gibt es nicht");
        }
        if p == bone || m.ancestors(p).iter().any(|a| a == bone) {
            anyhow::bail!("«{p}» liegt unter «{bone}», das gäbe eine Schleife");
        }
    }
    let i = m.bone_index(bone).unwrap();
    m.bones[i].parent = parent.map(String::from);
    // parents must come before children in the file
    let mut ordered = Vec::new();
    let mut done: HashSet<String> = HashSet::new();
    while ordered.len() < m.bones.len() {
        let before = ordered.len();
        for b in &m.bones {
            if !done.contains(&b.name) && b.parent.as_ref().is_none_or(|p| done.contains(p) || m.bone(p).is_none()) {
                done.insert(b.name.clone());
                ordered.push(b.clone());
            }
        }
        if ordered.len() == before {
            break;
        }
    }
    m.bones = ordered;
    Ok(())
}

pub fn set_rotation(m: &mut Model, bone: &str, r: Vec3) -> anyhow::Result<()> {
    let i = m.bone_index(bone).ok_or_else(|| anyhow::anyhow!("Bone «{bone}» gibt es nicht"))?;
    m.bones[i].rotation = r;
    Ok(())
}

/// Moves the model so it stands on y = 0, centred on x and z.
pub fn ground(m: &mut Model) -> Vec3 {
    let (lo, hi) = geom::bounds(m, &Pose::new());
    let d = [-(lo[0] + hi[0]) / 2.0, -lo[1], -(lo[2] + hi[2]) / 2.0];
    translate(m, d);
    d
}

// ---------------------------------------------------------------- optimize

#[derive(Debug, Default)]
pub struct OptReport {
    pub cubes_removed: usize,
    pub faces_removed: usize,
}

/// Bones that never move: neither they nor an ancestor have animation tracks.
fn still_bones(m: &Model) -> HashSet<String> {
    let animated: HashSet<&str> = m.animations.iter().flat_map(|a| a.tracks.iter().map(|t| t.bone.as_str())).collect();
    m.bones
        .iter()
        .filter(|b| !animated.contains(b.name.as_str()) && !m.ancestors(&b.name).iter().any(|a| animated.contains(a.as_str())))
        .map(|b| b.name.clone())
        .collect()
}

/// World AABB of a cube if it is axis-aligned in rest pose (no cube or bone rotation on the way).
fn aabb(m: &Model, bi: usize, ci: usize) -> Option<(Vec3, Vec3)> {
    let b = &m.bones[bi];
    let c = &b.cubes[ci];
    if c.is_rotated() || b.rotation.iter().any(|x| *x != 0.0) || m.ancestors(&b.name).iter().any(|a| m.bone(a).is_some_and(|x| x.rotation.iter().any(|v| *v != 0.0))) {
        return None;
    }
    let i = c.inflate;
    let to = c.to();
    Some(([c.from[0] - i, c.from[1] - i, c.from[2] - i], [to[0] + i, to[1] + i, to[2] + i]))
}

/// Is every texel of the cube opaque (so it hides what is behind or inside it)?
fn opaque(quads: &[geom::Quad], tex: &Texture, m: &Model, bi: usize, ci: usize) -> bool {
    let (sx, sy) = (tex.w as f64 / m.tex_w.max(1) as f64, tex.h as f64 / m.tex_h.max(1) as f64);
    let mine: Vec<&geom::Quad> = quads.iter().filter(|q| q.bone == bi && q.cube == ci).collect();
    if mine.len() < 6 {
        return false; // a missing face is a hole
    }
    let mut ok = true;
    for q in mine {
        geom::each_texel(q, sx, sy, |tx, ty, _, _, _| {
            if tex.get(tx, ty)[3] < 250 {
                ok = false;
            }
        });
    }
    ok
}

/// Removes cubes hidden inside other cubes and faces covered by neighbours. Only touches bones
/// that move together (same bone, or bones without animation), so nothing opens up in motion.
pub fn optimize(m: &mut Model, tex: &Texture) -> OptReport {
    let mut rep = OptReport::default();
    let still = still_bones(m);
    let quads = geom::quads(m, &Pose::new());
    let mut list: Vec<(usize, usize, Vec3, Vec3, bool)> = Vec::new();
    for bi in 0..m.bones.len() {
        for ci in 0..m.bones[bi].cubes.len() {
            if let Some((lo, hi)) = aabb(m, bi, ci) {
                list.push((bi, ci, lo, hi, opaque(&quads, tex, m, bi, ci)));
            }
        }
    }
    let together = |a: usize, b: usize, m: &Model| a == b || (still.contains(&m.bones[a].name) && still.contains(&m.bones[b].name));
    let eps = 1e-6;
    // 1. cubes inside an opaque cube (or of zero volume and no extent at all)
    let mut remove: HashSet<(usize, usize)> = HashSet::new();
    for (i, &(bi, ci, lo, hi, _)) in list.iter().enumerate() {
        if (0..3).all(|a| hi[a] - lo[a] < eps) {
            remove.insert((bi, ci));
            continue;
        }
        for (j, &(bj, cj, lo2, hi2, op)) in list.iter().enumerate() {
            if i == j || !op || remove.contains(&(bj, cj)) || !together(bi, bj, m) {
                continue;
            }
            // strictly inside (touching the container's faces would z-fight anyway)
            if (0..3).all(|a| lo[a] >= lo2[a] + eps && hi[a] <= hi2[a] - eps) {
                remove.insert((bi, ci));
                break;
            }
        }
    }
    // 2. faces covered by an opaque neighbour (per-face UV only; Box UV is converted first)
    let mut cull: Vec<(usize, usize, &'static str)> = Vec::new();
    for &(bi, ci, lo, hi, _) in &list {
        if remove.contains(&(bi, ci)) {
            continue;
        }
        for (ax, plus, name) in [(0, true, "east"), (0, false, "west"), (1, true, "up"), (1, false, "down"), (2, true, "south"), (2, false, "north")] {
            let plane = if plus { hi[ax] } else { lo[ax] };
            let (u, v) = ((ax + 1) % 3, (ax + 2) % 3);
            let covered = list.iter().any(|&(bj, cj, lo2, hi2, op)| {
                op && (bj, cj) != (bi, ci)
                    && !remove.contains(&(bj, cj))
                    && together(bi, bj, m)
                    && if plus { lo2[ax] <= plane + eps && hi2[ax] > plane + eps } else { hi2[ax] >= plane - eps && lo2[ax] < plane - eps }
                    && lo2[u] <= lo[u] + eps
                    && hi2[u] >= hi[u] - eps
                    && lo2[v] <= lo[v] + eps
                    && hi2[v] >= hi[v] - eps
            });
            if covered {
                cull.push((bi, ci, name));
            }
        }
    }
    if !cull.is_empty() {
        box_to_faces(m);
    }
    for (bi, ci, name) in cull {
        if let Uv::PerFace(l) = &mut m.bones[bi].cubes[ci].uv {
            let before = l.len();
            l.retain(|f| f.name != name);
            rep.faces_removed += before - l.len();
        }
    }
    let mut keys: Vec<(usize, usize)> = remove.into_iter().collect();
    keys.sort_by(|a, b| b.cmp(a));
    for (bi, ci) in keys {
        m.bones[bi].cubes.remove(ci);
        rep.cubes_removed += 1;
    }
    rep
}

// ---------------------------------------------------------------- texture variants

fn rgb_to_hsv(c: [u8; 3]) -> [f64; 3] {
    let [r, g, b] = c.map(|x| x as f64 / 255.0);
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let d = max - min;
    let h = if d == 0.0 {
        0.0
    } else if max == r {
        60.0 * (((g - b) / d).rem_euclid(6.0))
    } else if max == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    [h, if max == 0.0 { 0.0 } else { d / max }, max]
}

fn hsv_to_rgb(h: [f64; 3]) -> [u8; 3] {
    let (hh, s, v) = (h[0].rem_euclid(360.0), h[1].clamp(0.0, 1.0), h[2].clamp(0.0, 1.0));
    let c = v * s;
    let x = c * (1.0 - ((hh / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (hh / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [r, g, b].map(|t| ((t + m) * 255.0).round().clamp(0.0, 255.0) as u8)
}

#[derive(Debug, Clone, Copy)]
pub struct ColorOpts {
    /// degrees
    pub hue: f64,
    /// factor
    pub saturation: f64,
    /// factor
    pub brightness: f64,
    /// multiply with this colour and blend by `tint_amount`
    pub tint: Option<[u8; 3]>,
    pub tint_amount: f64,
    /// leave glowing texels alone (eyes stay eyes)
    pub keep_glow: bool,
}

impl Default for ColorOpts {
    fn default() -> Self {
        ColorOpts { hue: 0.0, saturation: 1.0, brightness: 1.0, tint: None, tint_amount: 0.5, keep_glow: true }
    }
}

/// Colour variant of a texture (other biome, rarer variant, team colour …).
pub fn recolor(t: &mut Texture, o: &ColorOpts) -> usize {
    let mut n = 0;
    for y in 0..t.h as i64 {
        for x in 0..t.w as i64 {
            let p = t.get(x, y);
            if p[3] == 0 || (o.keep_glow && t.glows(x, y)) {
                continue;
            }
            let mut hsv = rgb_to_hsv([p[0], p[1], p[2]]);
            hsv[0] += o.hue;
            hsv[1] *= o.saturation;
            hsv[2] *= o.brightness;
            let mut c = hsv_to_rgb(hsv);
            if let Some(tc) = o.tint {
                for k in 0..3 {
                    let mult = c[k] as f64 * tc[k] as f64 / 255.0;
                    c[k] = (c[k] as f64 * (1.0 - o.tint_amount) + mult * o.tint_amount).round() as u8;
                }
            }
            let emit = t.glows(x, y);
            t.set(x, y, [c[0], c[1], c[2], p[3]]);
            if emit {
                t.set_emit(x, y);
            }
            n += 1;
        }
    }
    n
}

/// Nearest-neighbour resize; the model's UV size stays, so this changes the texel density.
pub fn resize(t: &Texture, w: u32, h: u32) -> Texture {
    let mut out = Texture::new(w, h);
    let glow = !t.emit.is_empty();
    for y in 0..h {
        for x in 0..w {
            let sx = (x as u64 * t.w as u64 / w as u64) as i64;
            let sy = (y as u64 * t.h as u64 / h as u64) as i64;
            out.set(x as i64, y as i64, t.get(sx, sy));
            if glow && t.glows(sx, sy) {
                out.set_emit(x as i64, y as i64);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(src: &str) -> Model {
        crate::compile(src).unwrap()
    }

    #[test]
    fn hsv_roundtrip() {
        for c in [[200, 30, 40], [12, 140, 133], [255, 255, 255], [0, 0, 0], [90, 90, 20]] {
            assert_eq!(hsv_to_rgb(rgb_to_hsv(c)), c);
        }
    }

    #[test]
    fn optimize_removes_inner_cube_and_shared_faces() {
        let mut x = m("model t\ntexture 64x64\nbone b pivot 0 0 0\n  cube big size 8 8 8 from -4 0 -4\n  cube inner size 2 2 2 from -1 3 -1\n  cube top size 8 4 8 from -4 8 -4\n");
        let tex = crate::texture::generate(&x);
        let r = optimize(&mut x, &tex);
        assert_eq!(r.cubes_removed, 1);
        // big's up face and top's down face touch each other
        assert!(r.faces_removed >= 2, "{r:?}");
        assert!(crate::validate::check(&x).iter().all(|d| d.level != crate::validate::Level::Error));
    }

    #[test]
    fn rename_delete_reparent() {
        let mut x = m(include_str!("../examples/test_mob.bf"));
        let first = x.bones.iter().find(|b| b.parent.is_some()).unwrap().name.clone();
        rename_bone(&mut x, &first, "neu").unwrap();
        assert!(x.bone("neu").is_some());
        reparent(&mut x, "neu", None).unwrap();
        assert!(x.bone("neu").unwrap().parent.is_none());
        let n = x.bones.len();
        delete_bone(&mut x, "neu").unwrap();
        assert!(x.bones.len() < n);
    }

    #[test]
    fn scale_doubles_size_and_keeps_texels() {
        let mut x = m("model t\ntexture 32x32\nbone b pivot 0 0 0\n  cube c size 4 4 4 at 0 2 0\n");
        scale(&mut x, 2.0, [0.0; 3]);
        assert_eq!(x.bones[0].cubes[0].size, [8.0, 8.0, 8.0]);
        assert!(matches!(x.bones[0].cubes[0].uv, Uv::PerFace(_)));
    }
}
