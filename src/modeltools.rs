//! Helpers for the everyday jobs around mobs and items: find slits, put feet on the ground,
//! measure hitboxes, make inventory icons, turn a drawn item into a flat 3D item, calm palettes.

use anyhow::{bail, ensure, Result};

use crate::anim::{pose_raw, sample};
use crate::geom::{self, apply_dir, inverse};
use crate::model::{Channel, Cube, FaceUv, Key, LoopMode, Model, Track, Uv, Vec3};
use crate::render::{bone_matrices, cube_corners, ident, Pose};
use crate::studio::{self, Camera, Opts};
use crate::texture::Texture;
use crate::validate::{Diag, Level};

/// `*` and `?` pattern, upper/lower case ignored.
pub fn matches(pat: &str, name: &str) -> bool {
    fn go(p: &[char], n: &[char]) -> bool {
        match p.first() {
            None => n.is_empty(),
            Some('*') => (0..=n.len()).any(|i| go(&p[1..], &n[i..])),
            Some('?') => !n.is_empty() && go(&p[1..], &n[1..]),
            Some(c) => n.first() == Some(c) && go(&p[1..], &n[1..]),
        }
    }
    let l = |s: &str| s.to_lowercase().chars().collect::<Vec<_>>();
    go(&l(pat), &l(name))
}

// ------------------------------------------------------------------ slits

/// Narrow gaps through which one can see past the model, looked for from eight directions.
pub fn slits(m: &Model) -> Vec<Diag> {
    const S: usize = 400;
    const R: i64 = 2; // a gap up to 2*R image pixels wide counts as a slit
    let cams: Vec<(f64, f64)> = [8.0, 32.0].iter().flat_map(|p| [0.0, 60.0, 120.0, 180.0].map(|y| (y, *p))).collect();
    let o = Opts { lit: false, ao: 0.0, transparent: true, background: [0; 3], outlines: false, aa: 1, scale: None };
    let found: Vec<Option<(usize, String, String)>> = std::thread::scope(|s| {
        let jobs: Vec<_> = cams
            .iter()
            .map(|(y, p)| {
                let (cam, o) = (Camera::new(*y, *p), &o);
                s.spawn(move || {
                    let img = studio::render(m, &Pose::new(), &cam, S as u32, S as u32, None, o);
                    let full: Vec<bool> = img.bone.iter().map(|b| *b > 0).collect();
                    let at = |v: &[bool], x: i64, y: i64, out: bool| if x < 0 || y < 0 || x >= S as i64 || y >= S as i64 { out } else { v[y as usize * S + x as usize] };
                    // closing = grow, then shrink; done per axis because the window is a square
                    let pass = |v: &[bool], horizontal: bool, grow: bool| -> Vec<bool> {
                        (0..S * S)
                            .map(|i| {
                                let (x, y) = ((i % S) as i64, (i / S) as i64);
                                let mut w = (-R..=R).map(|k| if horizontal { at(v, x + k, y, !grow) } else { at(v, x, y + k, !grow) });
                                if grow { w.any(|b| b) } else { w.all(|b| b) }
                            })
                            .collect()
                    };
                    let grown = pass(&pass(&full, true, true), false, true);
                    let closed = pass(&pass(&grown, true, false), false, false);
                    let gap: Vec<bool> = (0..S * S).map(|i| closed[i] && !full[i]).collect();
                    // connected pieces of the gap; short ones are only corners
                    let mut seen = vec![false; S * S];
                    let mut best: Option<Vec<usize>> = None;
                    let mut total = 0;
                    for i in 0..S * S {
                        if !gap[i] || seen[i] {
                            continue;
                        }
                        let (mut todo, mut piece) = (vec![i], vec![]);
                        seen[i] = true;
                        while let Some(j) = todo.pop() {
                            piece.push(j);
                            let (x, y) = ((j % S) as i64, (j / S) as i64);
                            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                                if at(&gap, x + dx, y + dy, false) {
                                    let k = ((y + dy) as usize) * S + (x + dx) as usize;
                                    if !seen[k] {
                                        seen[k] = true;
                                        todo.push(k);
                                    }
                                }
                            }
                        }
                        if piece.len() >= 24 {
                            total += piece.len();
                            if best.as_ref().is_none_or(|b| b.len() < piece.len()) {
                                best = Some(piece);
                            }
                        }
                    }
                    best.map(|piece| {
                        // the bones around the largest gap
                        let mut near = std::collections::BTreeMap::<u16, usize>::new();
                        for j in &piece {
                            let (x, y) = ((j % S) as i64, (j / S) as i64);
                            for dy in -R - 1..=R + 1 {
                                for dx in -R - 1..=R + 1 {
                                    if at(&full, x + dx, y + dy, false) {
                                        *near.entry(img.bone[((y + dy) as usize) * S + (x + dx) as usize]).or_default() += 1;
                                    }
                                }
                            }
                        }
                        let mut v: Vec<_> = near.into_iter().collect();
                        v.sort_by_key(|e| std::cmp::Reverse(e.1));
                        let name = |i: usize| v.get(i).or(v.first()).and_then(|e| m.bones.get(e.0 as usize - 1)).map_or(String::new(), |b| b.name.clone());
                        (total, name(0), name(1))
                    })
                })
            })
            .collect();
        jobs.into_iter().map(|j| j.join().ok().flatten()).collect()
    });
    // one finding per pair of bones, with the best direction to look from
    let mut by: Vec<(String, String, usize, (f64, f64), usize)> = Vec::new();
    for (f, cam) in found.into_iter().zip(cams) {
        let Some((n, mut a, mut b)) = f else { continue };
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        match by.iter_mut().find(|e| e.0 == a && e.1 == b) {
            Some(e) => {
                e.4 += 1;
                if n > e.2 {
                    (e.2, e.3) = (n, cam);
                }
            }
            None => by.push((a, b, n, cam, 1)),
        }
    }
    by.sort_by_key(|e| std::cmp::Reverse(e.2));
    by.into_iter()
        // one bone, one direction: two far parts that only happen to pass close to each other
        .filter(|e| e.0 != e.1 || e.4 > 1)
        .map(|(a, b, n, cam, views)| {
            let place = if a == b { format!("bei «{a}»") } else { format!("zwischen «{a}» und «{b}»") };
            Diag {
                level: Level::Warn,
                line: None,
                code: "schlitz",
                msg: format!("Schmaler Spalt {place} ({n} Bildpunkte, aus {views} von 8 Richtungen). Ansehen: --cam {},{}. Teile 0,5 bis 1 px überlappen lassen oder die Lücke deutlich breiter machen", cam.0, cam.1),
            }
        })
        .collect()
}

// ------------------------------------------------------------------ feet on the ground

fn is_leg(n: &str) -> bool {
    let n = n.to_lowercase();
    ["leg", "bein", "foot", "fuss", "paw", "pfote", "hoof", "huf", "claw_foot"].iter().any(|w| n.contains(w))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum GroundMode {
    /// lift each leg on its own; the body keeps its motion
    Legs,
    /// lift the whole animal
    Body,
}

fn bake_track(m: &Model, bone: &str, channel: Channel, clip: usize, times: &[f64], add: &[Vec3]) -> Track {
    let a = &m.animations[clip];
    let old = a.tracks.iter().find(|t| t.bone == bone && t.channel == channel);
    let base = if channel == Channel::Scale { [1.0; 3] } else { [0.0; 3] };
    let keys = times
        .iter()
        .zip(add)
        .map(|(t, d)| {
            let v = old.map_or(base, |o| sample(o, *t));
            Key { time: *t, value: [v[0] + d[0], v[1] + d[1], v[2] + d[2]].map(|x| (x * 1000.0).round() / 1000.0), ease: "linear".into(), line: None }
        })
        .collect();
    Track { bone: bone.into(), channel, keys }
}

/// Drops keys that lie on the straight line between their neighbours.
fn thin(keys: &mut Vec<Key>, tol: f64) {
    let mut out: Vec<Key> = Vec::new();
    let mut i = 0;
    while i < keys.len() {
        out.push(keys[i].clone());
        let mut j = i + 1;
        while j + 1 < keys.len() {
            let (a, b) = (&keys[i], &keys[j + 1]);
            let ok = keys[i + 1..=j].iter().all(|k| {
                let x = (k.time - a.time) / (b.time - a.time);
                (0..3).all(|c| (a.value[c] + (b.value[c] - a.value[c]) * x - k.value[c]).abs() <= tol)
            });
            if !ok {
                break;
            }
            j += 1;
        }
        i = j;
    }
    *keys = out;
}

/// Raises legs (or the body) wherever a clip pushes them below y = 0.
/// Returns per clip the depth before and after.
pub fn ground_clips(m: &mut Model, clip: Option<&str>, mode: GroundMode) -> Result<Vec<(String, f64, f64)>> {
    let roots: Vec<usize> = match mode {
        GroundMode::Body => (0..m.bones.len()).filter(|i| m.bones[*i].parent.as_ref().is_none_or(|p| m.bone_index(p).is_none())).collect(),
        GroundMode::Legs => (0..m.bones.len()).filter(|i| is_leg(&m.bones[*i].name) && !m.ancestors(&m.bones[*i].name).iter().any(|a| is_leg(a))).collect(),
    };
    ensure!(!roots.is_empty(), "keine Beine gefunden (Bone-Namen mit leg, bein, foot, fuss, paw, pfote oder huf); mit --body wird das ganze Tier angehoben");
    let below: Vec<Vec<usize>> = roots
        .iter()
        .map(|r| (0..m.bones.len()).filter(|i| i == r || m.ancestors(&m.bones[*i].name).contains(&m.bones[*r].name)).collect())
        .collect();
    let deepest = |m: &Model, bones: &[usize], pose: &Pose| -> f64 {
        let mats = bone_matrices(m, pose);
        bones.iter().flat_map(|b| (0..m.bones[*b].cubes.len()).flat_map(|c| cube_corners(m, &mats, *b, c)).collect::<Vec<_>>()).map(|p| p[1]).fold(f64::MAX, f64::min)
    };
    let mut out = Vec::new();
    for ci in 0..m.animations.len() {
        if clip.is_some_and(|c| c != m.animations[ci].name) {
            continue;
        }
        let (name, len) = (m.animations[ci].name.clone(), m.animations[ci].length);
        let mut times: Vec<f64> = m.animations[ci].tracks.iter().flat_map(|t| t.keys.iter().map(|k| k.time)).filter(|t| *t <= len).collect();
        let n = ((len * 24.0).ceil() as usize).clamp(1, 2400);
        times.extend((0..=n).map(|i| len * i as f64 / n as f64));
        times.sort_by(f64::total_cmp);
        times.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
        let worst = |m: &Model| -> f64 { times.iter().map(|t| { let p = pose_raw(&m.animations[ci], *t); below.iter().map(|b| deepest(m, b, &p)).fold(f64::MAX, f64::min) }).fold(f64::MAX, f64::min) };
        let before = worst(m);
        // less than a fifth of a pixel is invisible and not worth extra keys
        if before > -0.2 {
            out.push((name, before.min(0.0), before.min(0.0)));
            continue;
        }
        for (r, bones) in roots.iter().zip(&below) {
            let mut lift: Vec<Vec3> = Vec::new();
            let mut any = false;
            for t in &times {
                let pose = pose_raw(&m.animations[ci], *t);
                let d = -deepest(m, bones, &pose);
                if d <= 0.0 || !d.is_finite() {
                    lift.push([0.0; 3]);
                    continue;
                }
                any = true;
                // "up" of the world, seen from the parent of this bone
                let mats = bone_matrices(m, &pose);
                let up = m.bones[*r].parent.as_ref().and_then(|p| m.bone_index(p)).map_or(ident(), |p| mats[p]);
                lift.push(apply_dir(&inverse(&up), [0.0, d + 0.01, 0.0]));
            }
            if !any {
                continue;
            }
            let bone = m.bones[*r].name.clone();
            let mut tr = bake_track(m, &bone, Channel::Position, ci, &times, &lift);
            if m.animations[ci].loop_mode == LoopMode::Loop && let Some(first) = tr.keys.first().map(|k| k.value) {
                tr.keys.last_mut().unwrap().value = first;
            }
            thin(&mut tr.keys, 0.02);
            let tracks = &mut m.animations[ci].tracks;
            match tracks.iter_mut().find(|t| t.bone == bone && t.channel == Channel::Position) {
                Some(t) => *t = tr,
                None => tracks.push(tr),
            }
        }
        let after = worst(m);
        out.push((name, before, after.min(0.0)));
    }
    if let (Some(c), true) = (clip, out.is_empty()) {
        bail!("Animation «{c}» gibt es nicht");
    }
    Ok(out)
}

// ------------------------------------------------------------------ hitbox

pub struct Hitbox {
    /// blocks
    pub width: f64,
    pub height: f64,
    pub eye: Option<f64>,
    /// size of everything, tails and wings included
    pub full: Vec3,
    /// (clip, blocks in front of the middle, time)
    pub reach: Vec<(String, f64, f64)>,
    /// boxes in pixels 0..16 for a block shape
    pub boxes: Vec<[f64; 6]>,
}

const THIN_PARTS: [&str; 16] = ["tail", "schwanz", "wing", "fluegel", "flügel", "horn", "ear", "ohr", "antenna", "fuehler", "whisker", "weapon", "waffe", "sword", "bow", "fin"];

/// Suggests an entity box: the body counts, tails, wings, horns and weapons do not.
pub fn hitbox(m: &Model, max_boxes: usize) -> Hitbox {
    let mats = bone_matrices(m, &Pose::new());
    let thin_part = |i: usize| {
        let t = |n: &str| { let n = n.to_lowercase(); n.split(['_', '.', '-']).any(|w| THIN_PARTS.iter().any(|p| w.trim_end_matches(char::is_numeric) == *p)) };
        t(&m.bones[i].name) || m.ancestors(&m.bones[i].name).iter().any(|a| t(a))
    };
    let mut cubes: Vec<(Vec3, Vec3, bool)> = Vec::new();
    for b in 0..m.bones.len() {
        for c in 0..m.bones[b].cubes.len() {
            let p = cube_corners(m, &mats, b, c);
            let lo = [0, 1, 2].map(|k| p.iter().map(|q| q[k]).fold(f64::MAX, f64::min));
            let hi = [0, 1, 2].map(|k| p.iter().map(|q| q[k]).fold(f64::MIN, f64::max));
            cubes.push((lo, hi, thin_part(b)));
        }
    }
    let over = |list: &[&(Vec3, Vec3, bool)]| -> (Vec3, Vec3) {
        let lo = [0, 1, 2].map(|k| list.iter().map(|c| c.0[k]).fold(f64::MAX, f64::min));
        let hi = [0, 1, 2].map(|k| list.iter().map(|c| c.1[k]).fold(f64::MIN, f64::max));
        (lo, hi)
    };
    let all: Vec<_> = cubes.iter().collect();
    if all.is_empty() {
        return Hitbox { width: 0.0, height: 0.0, eye: None, full: [0.0; 3], reach: vec![], boxes: vec![] };
    }
    let (flo, fhi) = over(&all);
    let body: Vec<_> = cubes.iter().filter(|c| !c.2).collect();
    let (lo, hi) = over(if body.is_empty() { &all } else { &body });
    // a Minecraft box is square: between the narrow and the long side, never wider than the long one
    let (sx, sz) = (hi[0] - lo[0], hi[2] - lo[2]);
    let (short, long) = (sx.min(sz), sx.max(sz));
    let width = if long > short * 1.6 { short + (long - short) * 0.35 } else { (short + long) / 2.0 };
    let round = |v: f64| (v / 16.0 * 20.0).round() / 20.0;
    let eye = (0..m.bones.len())
        .find(|i| ["eye", "auge", "pupil"].iter().any(|w| m.bones[*i].name.to_lowercase().contains(w)))
        .or_else(|| m.bones.iter().position(|b| ["head", "kopf"].contains(&b.name.to_lowercase().as_str())))
        .and_then(|b| {
            let p: Vec<Vec3> = (0..m.bones[b].cubes.len()).flat_map(|c| cube_corners(m, &mats, b, c)).collect();
            (!p.is_empty()).then(|| p.iter().map(|q| q[1]).sum::<f64>() / p.len() as f64 / 16.0)
        });
    let mut reach = Vec::new();
    for a in &m.animations {
        let n = a.name.to_lowercase();
        if !["attack", "bite", "biss", "slam", "sweep", "angriff", "schlag", "stomp", "strike", "charge", "stich"].iter().any(|w| n.contains(w)) {
            continue;
        }
        let steps = ((a.length * 20.0).ceil() as usize).clamp(1, 1200);
        let best = (0..=steps)
            .map(|i| a.length * i as f64 / steps as f64)
            .map(|t| {
                let p = pose_raw(a, t);
                let mats = bone_matrices(m, &p);
                let z = (0..m.bones.len()).flat_map(|b| (0..m.bones[b].cubes.len()).map(move |c| (b, c))).flat_map(|(b, c)| cube_corners(m, &mats, b, c)).map(|q| -q[2]).fold(f64::MIN, f64::max);
                (z / 16.0, t)
            })
            .max_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((z, t)) = best {
            reach.push((a.name.clone(), z, t));
        }
    }
    // block shape: merge the pair of boxes that adds the least empty space until few enough remain
    let mut boxes: Vec<(Vec3, Vec3)> = cubes.iter().map(|c| (c.0, c.1)).collect();
    let vol = |b: &(Vec3, Vec3)| (0..3).map(|k| b.1[k] - b.0[k]).product::<f64>();
    let join = |a: &(Vec3, Vec3), b: &(Vec3, Vec3)| ([0, 1, 2].map(|k| a.0[k].min(b.0[k])), [0, 1, 2].map(|k| a.1[k].max(b.1[k])));
    boxes.sort_by(|a, b| vol(b).total_cmp(&vol(a)));
    boxes.truncate(400);
    while boxes.len() > max_boxes.max(1) {
        let mut best = (f64::MAX, 0, 1);
        for i in 0..boxes.len() {
            for j in i + 1..boxes.len() {
                let w = vol(&join(&boxes[i], &boxes[j])) - vol(&boxes[i]) - vol(&boxes[j]);
                if w < best.0 {
                    best = (w, i, j);
                }
            }
        }
        let b = boxes.swap_remove(best.2);
        boxes[best.1] = join(&boxes[best.1], &b);
    }
    let r = |v: f64| (v * 4.0).round() / 4.0;
    // model x is mirrored against the block: front -z = north, right +x = west
    let boxes = boxes.iter().map(|(a, b)| [r(8.0 - b[0]), r(a[1]), r(8.0 + a[2]), r(8.0 - a[0]), r(b[1]), r(8.0 + b[2])]).collect();
    Hitbox { width: round(width), height: round(hi[1] - lo[1].min(0.0).max(lo[1])), eye, full: [0, 1, 2].map(|k| (fhi[k] - flo[k]) / 16.0), reach, boxes }
}

impl Hitbox {
    pub fn java(&self) -> String {
        let f = |v: f64| { let s = format!("{v:.2}"); s.trim_end_matches('0').trim_end_matches('.').to_string() };
        let fl = |v: f64| { let s = f(v); if s.contains('.') { format!("{s}F") } else { format!("{s}.0F") } };
        let mut s = format!("// Kreatur\n.sized({}, {})", fl(self.width), fl(self.height));
        if let Some(e) = self.eye {
            s.push_str(&format!(" // Augenhöhe {}", fl(e)));
        }
        s.push_str("\n// Block\nprivate static final VoxelShape SHAPE = Shapes.or(\n");
        let rows: Vec<String> = self.boxes.iter().map(|b| format!("    Block.box({})", b.map(f).join(", "))).collect();
        s.push_str(&rows.join(",\n"));
        s.push_str(");\n");
        s
    }
}

// ------------------------------------------------------------------ icon

/// Inventory picture: transparent, cropped, dark outline, few calm colours.
pub fn icon(m: &Model, tex: &Texture, cam: &Camera, size: u32, colors: usize, outline: bool) -> Result<Texture> {
    ensure!((8..=1024).contains(&size), "--size 8 bis 1024");
    let k = (1536 / size).clamp(1, 24);
    let big = size * k;
    let o = Opts { lit: true, ao: 0.0, transparent: true, background: [0; 3], outlines: false, aa: 1, scale: None };
    let first = studio::render(m, &Pose::new(), cam, big, big, Some(tex), &o);
    let bb = |b: &[u16]| {
        let (mut x0, mut y0, mut x1, mut y1) = (big, big, 0, 0);
        for (i, v) in b.iter().enumerate() {
            if *v > 0 {
                let (x, y) = (i as u32 % big, i as u32 / big);
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x + 1), y1.max(y + 1));
            }
        }
        (x0, y0, x1, y1)
    };
    let (x0, y0, x1, y1) = bb(&first.bone);
    ensure!(x1 > x0, "das Modell ist leer");
    // fill the picture, one pixel of air for the outline
    let room = (size - if outline { 2 } else { 0 }) as f64;
    let side = (x1 - x0).max(y1 - y0) as f64;
    let step = side / room;
    let (cx, cy) = ((x0 + x1) as f64 / 2.0, (y0 + y1) as f64 / 2.0);
    let mut t = Texture::new(size, size);
    let n = 8;
    for y in 0..size {
        for x in 0..size {
            let (mut s, mut a) = ([0.0; 3], 0);
            for j in 0..n {
                for i in 0..n {
                    let px = cx + (x as f64 + (i as f64 + 0.5) / n as f64 - size as f64 / 2.0) * step;
                    let py = cy + (y as f64 + (j as f64 + 0.5) / n as f64 - size as f64 / 2.0) * step;
                    if px < 0.0 || py < 0.0 || px >= big as f64 || py >= big as f64 {
                        continue;
                    }
                    let q = py as usize * big as usize + px as usize;
                    if first.bone[q] > 0 {
                        (0..3).for_each(|c| s[c] += first.rgb[q * 3 + c] as f64);
                        a += 1;
                    }
                }
            }
            if a * 5 >= n * n * 2 {
                let c = s.map(|v| (v / a as f64).round() as u8);
                t.set(x as i64, y as i64, [c[0], c[1], c[2], 255]);
            }
        }
    }
    if colors > 0 {
        calm(&mut t, colors);
    }
    if outline {
        let old = t.clone();
        for y in 0..size as i64 {
            for x in 0..size as i64 {
                if old.get(x, y)[3] > 0 {
                    continue;
                }
                let near = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|(a, b)| (x + a, y + b)).filter(|(a, b)| *a >= 0 && *b >= 0 && *a < size as i64 && *b < size as i64).map(|(a, b)| old.get(a, b)).find(|c| c[3] > 0);
                if let Some(c) = near {
                    t.set(x, y, [c[0] / 4, c[1] / 4, c[2] / 4, 255]);
                }
            }
        }
    }
    Ok(t)
}

// ------------------------------------------------------------------ flat item

/// A drawn item (sword, key, coin) as flat geometry: thin, no blocks sticking out, original pixels.
/// `length` = size of the longer picture side in model pixels, `thick` = thickness.
pub fn sprite(tex: &Texture, name: &str, length: f64, thick: f64) -> Result<Model> {
    ensure!(tex.w <= 256 && tex.h <= 256, "das Bild darf höchstens 256x256 sein");
    ensure!(length > 0.0 && thick > 0.0 && length.is_finite() && thick.is_finite(), "--length und --thick müssen grösser als 0 sein");
    let (w, h) = (tex.w as usize, tex.h as usize);
    let on = |x: usize, y: usize| tex.get(x as i64, y as i64)[3] >= 128;
    let mut used = vec![false; w * h];
    let k = length / w.max(h) as f64;
    let mut m = Model { name: name.into(), tex_w: tex.w, tex_h: tex.h, bones: vec![], has_mesh: false, animations: vec![], look: Default::default() };
    let mut cubes = Vec::new();
    for y in 0..h {
        for x in 0..w {
            if used[y * w + x] || !on(x, y) {
                continue;
            }
            // widest strip, then as far down as the whole strip is solid
            let mut bw = 1;
            while x + bw < w && on(x + bw, y) && !used[y * w + x + bw] {
                bw += 1;
            }
            let mut bh = 1;
            while y + bh < h && (x..x + bw).all(|i| on(i, y + bh) && !used[(y + bh) * w + i]) {
                bh += 1;
            }
            for j in y..y + bh {
                used[j * w + x..j * w + x + bw].fill(true);
            }
            let (fx, fy, fw, fh) = (x as f64, y as f64, bw as f64, bh as f64);
            let f = |n: &str, uv: [f64; 2], size: [f64; 2]| FaceUv { name: n.into(), uv, size, rotation: 0 };
            // seen from the front (-z) the mob's right (+x) is on the left
            let mut faces = vec![f("north", [fx, fy], [fw, fh]), f("south", [fx + fw, fy], [-fw, fh])];
            // rims only where there is air next to them
            if y == 0 || (x..x + bw).any(|i| !on(i, y - 1)) {
                faces.push(f("up", [fx, fy], [fw, 1.0]));
            }
            if y + bh == h || (x..x + bw).any(|i| !on(i, y + bh)) {
                faces.push(f("down", [fx, fy + fh - 1.0], [fw, 1.0]));
            }
            if x == 0 || (y..y + bh).any(|j| !on(x - 1, j)) {
                faces.push(f("east", [fx, fy], [1.0, fh]));
            }
            if x + bw == w || (y..y + bh).any(|j| !on(x + bw, j)) {
                faces.push(f("west", [fx + fw - 1.0, fy], [1.0, fh]));
            }
            cubes.push(Cube {
                name: format!("p{}", cubes.len()),
                from: [(w as f64 / 2.0 - fx - fw) * k, (h as f64 - fy - fh) * k, -thick / 2.0],
                size: [fw * k, fh * k, thick],
                pivot: None,
                rotation: [0.0; 3],
                inflate: 0.0,
                mirror: false,
                uv: Uv::PerFace(faces),
                line: None,
            });
        }
    }
    ensure!(!cubes.is_empty(), "das Bild ist leer (alles durchsichtig)");
    m.bones.push(crate::model::Bone { name: "item".into(), parent: None, pivot: [0.0; 3], rotation: [0.0; 3], cubes, locators: vec![], line: None });
    Ok(m)
}

// ------------------------------------------------------------------ palette

/// Colours of a texture with their share, most common first.
pub fn palette(t: &Texture) -> Vec<([u8; 3], usize)> {
    let mut n = std::collections::HashMap::<[u8; 3], usize>::new();
    for p in t.rgba.chunks(4).filter(|p| p[3] > 0) {
        *n.entry([p[0], p[1], p[2]]).or_default() += 1;
    }
    let mut v: Vec<_> = n.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v
}

fn recolour(t: &mut Texture, keep_glow: bool, f: impl Fn([u8; 3]) -> [u8; 3]) -> usize {
    let mut n = 0;
    for y in 0..t.h as i64 {
        for x in 0..t.w as i64 {
            let (p, glow) = (t.get(x, y), t.glows(x, y));
            if p[3] == 0 || (glow && keep_glow) {
                continue;
            }
            let c = f([p[0], p[1], p[2]]);
            if c != [p[0], p[1], p[2]] {
                t.set(x, y, [c[0], c[1], c[2], p[3]]);
                if glow {
                    t.set_emit(x, y);
                }
                n += 1;
            }
        }
    }
    n
}

/// Reduces a texture to `n` colours that are already typical for it.
pub fn calm(t: &mut Texture, n: usize) -> usize {
    let list = palette(t);
    let mut g = crate::voxel::Grid::new(list.len().max(1), 1, 1, 1.0, [0.0; 3]);
    for (i, (c, _)) in list.iter().enumerate() {
        g.fill[i] = true;
        g.color[i] = [c[0], c[1], c[2], 255];
    }
    crate::mesh::calm(&mut g, n);
    let map: std::collections::HashMap<[u8; 3], [u8; 3]> = list.iter().enumerate().map(|(i, (c, _))| (*c, [g.color[i][0], g.color[i][1], g.color[i][2]])).collect();
    recolour(t, false, |c| map[&c])
}

fn lum(c: [u8; 3]) -> f64 {
    0.2126 * c[0] as f64 + 0.7152 * c[1] as f64 + 0.0722 * c[2] as f64
}

/// Colours by brightness: the darkest texel gets the first colour of `ramp`, the brightest the last.
/// `from`: only texels within `near` of this colour.
pub fn ramp(t: &mut Texture, ramp: &[[u8; 3]], from: Option<([u8; 3], f64)>, keep_glow: bool) -> usize {
    let hit = |c: [u8; 3]| from.is_none_or(|(f, r)| (0..3).map(|k| (c[k] as f64 - f[k] as f64).powi(2)).sum::<f64>().sqrt() <= r);
    let mut l: Vec<f64> = palette(t).iter().filter(|c| hit(c.0)).flat_map(|c| std::iter::repeat_n(lum(c.0), c.1.min(4000))).collect();
    if ramp.is_empty() || l.is_empty() {
        return 0;
    }
    l.sort_by(f64::total_cmp);
    let q = |f: f64| l[((l.len() - 1) as f64 * f) as usize];
    let (lo, hi) = (q(0.02), q(0.98));
    recolour(t, keep_glow, |c| {
        if !hit(c) {
            return c;
        }
        let x = if hi - lo < 1.0 { 0.5 } else { ((lum(c) - lo) / (hi - lo)).clamp(0.0, 1.0) } * (ramp.len() - 1) as f64;
        let i = (x as usize).min(ramp.len().saturating_sub(2));
        let j = (i + 1).min(ramp.len() - 1);
        [0, 1, 2].map(|k| (ramp[i][k] as f64 + (ramp[j][k] as f64 - ramp[i][k] as f64) * (x - i as f64)).round() as u8)
    })
}

/// Share (0..1) of lonely texels: brighter or darker than all four neighbours on the same face by
/// more than 45 of 255. High values look like confetti.
pub fn confetti(m: &Model, t: &Texture) -> f64 {
    let (sx, sy) = (t.w as f64 / m.tex_w.max(1) as f64, t.h as f64 / m.tex_h.max(1) as f64);
    let (mut all, mut odd) = (0usize, 0usize);
    let mut seen = std::collections::HashSet::new();
    for q in geom::quads(m, &Pose::new()) {
        let Some(uv) = &q.uv else { continue };
        let (x0, y0, w, h) = geom::texel_rect(uv, sx, sy);
        if !seen.insert((x0, y0, w, h)) || w * h > 1 << 24 {
            continue;
        }
        let (x1, y1) = (x0 + w, y0 + h);
        for y in y0..y1 {
            for x in x0..x1 {
                let c = t.get(x, y);
                if c[3] < 128 || t.glows(x, y) {
                    continue;
                }
                all += 1;
                let l = lum([c[0], c[1], c[2]]);
                let near: Vec<f64> = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|(a, b)| (x + a, y + b)).filter(|(a, b)| *a >= x0 && *a < x1 && *b >= y0 && *b < y1).map(|(a, b)| t.get(a, b)).filter(|n| n[3] >= 128).map(|n| lum([n[0], n[1], n[2]])).collect();
                if near.len() >= 3 && (near.iter().all(|n| l - n > 45.0) || near.iter().all(|n| n - l > 45.0)) {
                    odd += 1;
                }
            }
        }
    }
    if all == 0 { 0.0 } else { odd as f64 / all as f64 }
}

pub fn hex(s: &str) -> Result<[u8; 3]> {
    let h = s.trim().trim_start_matches('#');
    ensure!(h.len() == 6 && h.is_ascii(), "«{s}»: erwartet eine Farbe wie #rrggbb");
    let b = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).map_err(|_| anyhow::anyhow!("«{s}»: erwartet eine Farbe wie #rrggbb"));
    Ok([b(0)?, b(2)?, b(4)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slit_between_two_parts() {
        let gap = crate::compile("model t\nbone a\ncube x size 8 8 8 at 0 0 0\nbone b\ncube y size 8 8 8 at 0 8.2 0").unwrap();
        let d = slits(&gap);
        assert!(d.iter().any(|d| d.msg.contains("«a» und «b»")), "{d:?}");
        let tight = crate::compile("model t\nbone a\ncube x size 8 8 8 at 0 0 0\nbone b\ncube y size 8 8 8 at 0 7.5 0").unwrap();
        assert!(slits(&tight).is_empty(), "{:?}", slits(&tight));
    }

    #[test]
    fn legs_are_lifted_out_of_the_ground() {
        let mut m = crate::compile("model t\nbone body pivot 0 8 0\ncube b size 8 6 8 at 0 6 0\nbone right_leg parent body pivot 2 6 0\ncube l size 2 6 2 at 2 0 0\nanim walk length 1 loop\nkey body pos 0 0 0 0\nkey body pos 0.5 0 -3 0\nkey body pos 1 0 0 0\nkey right_leg rot 0 0 0 0\nkey right_leg rot 1 0 0 0").unwrap();
        let r = ground_clips(&mut m, None, GroundMode::Legs).unwrap();
        assert!(r[0].1 < -2.9 && r[0].2 > -0.05, "{r:?}");
        // the body still bobs
        assert!(m.animations[0].tracks.iter().any(|t| t.bone == "body" && t.keys.iter().any(|k| k.value[1] == -3.0)));
        assert!(m.animations[0].tracks.iter().find(|t| t.bone == "right_leg" && t.channel == Channel::Position).unwrap().keys.len() < 8);
    }

    #[test]
    fn tail_does_not_widen_the_hitbox() {
        let m = crate::compile("model t\ntexture 256x256\nbone body\ncube b size 16 16 16 at 0 0 0\nbone tail parent body pivot 0 8 8\ncube t size 4 4 40 at 0 6 28").unwrap();
        let h = hitbox(&m, 4);
        assert_eq!((h.width, h.height), (1.0, 1.0));
        assert!(h.full[2] > 3.0);
        assert!(h.java().contains(".sized(1.0F, 1.0F)") && h.java().contains("Block.box(0, 0, 0, 16, 16, 16)"), "{}", h.java());
    }

    #[test]
    fn flat_item_keeps_its_pixels() {
        let mut t = Texture::new(16, 16);
        for i in 2..14 {
            t.set(i, 15 - i, [200, 200, 210, 255]);
            t.set(i, 14 - i, [90, 90, 100, 255]);
        }
        let m = sprite(&t, "schwert", 16.0, 0.6).unwrap();
        assert!(m.bones[0].cubes.iter().all(|c| c.size[2] == 0.6));
        let area: f64 = m.bones[0].cubes.iter().map(|c| c.size[0] * c.size[1]).sum();
        assert_eq!(area, 24.0);
        let img = studio::render(&m, &Pose::new(), &Camera::named("front").unwrap(), 160, 160, Some(&t), &Opts { lit: false, outlines: false, ..Default::default() });
        assert!(img.rgb.chunks(3).any(|c| c == [200, 200, 210]) && img.rgb.chunks(3).any(|c| c == [90, 90, 100]));
    }

    #[test]
    fn icon_fills_the_picture() {
        let m = crate::compile("model t\nbone a\ncube x size 2 12 2 at 0 0 0 color #cc3322").unwrap();
        let t = icon(&m, &crate::texture::generate(&m), &Camera::new(-35.0, 25.0), 16, 6, true).unwrap();
        let rows = (0..16).filter(|y| (0..16).any(|x| t.get(x, *y)[3] > 0)).count();
        assert!(rows >= 15, "{rows}");
        assert_eq!(t.get(0, 0)[3], 0);
    }

    #[test]
    fn ramps_and_patterns() {
        let mut t = Texture::new(3, 1);
        for (i, v) in [10, 120, 240].iter().enumerate() {
            t.set(i as i64, 0, [*v, *v, *v, 255]);
        }
        ramp(&mut t, &[hex("#000080").unwrap(), hex("#ffffff").unwrap()], None, true);
        assert_eq!(t.get(0, 0), [0, 0, 128, 255]);
        assert_eq!(t.get(2, 0), [255, 255, 255, 255]);
        assert!(matches("*horn*", "Linkes_Horn_2") && !matches("horn", "horn_2") && hex("#12").is_err());
    }
}
