//! Pictures and text cuts of a building plan, without the game: every pixel is a ray through the
//! block grid, with sun, shadow, soft corners, glass, water and (at night) the light of lamps.

use std::path::PathBuf;

use anyhow::{ensure, Result};

use crate::blocks::{self, Shape, Skin, State};
use crate::plan::{Plan, VOID};
use crate::render::Image;
use crate::studio::Camera;

pub struct Opts {
    pub width: u32,
    pub height: u32,
    /// samples per pixel and axis (1..4)
    pub aa: u32,
    /// only block light and a little moonlight
    pub night: bool,
    /// folders with real textures (mod resources, unpacked vanilla assets)
    pub assets: Vec<PathBuf>,
    /// hides everything outside this box (plan coordinates, both corners included)
    pub keep: Option<([i64; 3], [i64; 3])>,
    pub cam: Camera,
}

struct Look {
    boxes: Vec<[f32; 6]>,
    full: bool,
    alpha: f32,
    glow: f32,
    skin: Skin,
}

struct Scene<'a> {
    p: &'a Plan,
    looks: Vec<Look>,
    /// look per cell, 0 = nothing
    cell: Vec<u32>,
    light: Option<Vec<u8>>,
}

const SUN: [f32; 3] = [0.42, 0.78, 0.46];

/// Named camera for buildings: compass side the camera stands on, `top`, or `yaw,pitch`.
pub fn camera(s: &str) -> Option<Camera> {
    Some(match s {
        "south" => Camera::new(180.0, 8.0),
        "north" => Camera::new(0.0, 8.0),
        "east" => Camera::new(90.0, 8.0),
        "west" => Camera::new(-90.0, 8.0),
        "se" => Camera::new(145.0, 28.0),
        "sw" => Camera::new(-145.0, 28.0),
        "ne" => Camera::new(35.0, 28.0),
        "nw" => Camera::new(-35.0, 28.0),
        o => return Camera::parse(o),
    })
}

/// Block light 0..15 of every cell.
pub fn light(p: &Plan, states: &[State]) -> Vec<u8> {
    let mut l = vec![0u8; p.cells.len()];
    let mut todo: Vec<Vec<usize>> = vec![Vec::new(); 16];
    let open: Vec<bool> = states.iter().map(|s| !s.solid() || s.translucent() || s.name.ends_with("leaves")).collect();
    for (i, c) in p.cells.iter().enumerate() {
        if *c != VOID {
            let v = states[*c as usize].light();
            if v > 0 {
                l[i] = v;
                todo[v as usize].push(i);
            }
        }
    }
    let [w, h, d] = p.size;
    for v in (2..16usize).rev() {
        while let Some(i) = todo[v].pop() {
            if l[i] as usize != v {
                continue;
            }
            let (x, z, y) = (i % w, i / w % d, i / w / d);
            let mut go = |ok: bool, j: usize| {
                if ok && (l[j] as usize) < v - 1 && (p.cells[j] == VOID || open[p.cells[j] as usize]) {
                    l[j] = (v - 1) as u8;
                    todo[v - 1].push(j);
                }
            };
            go(x > 0, i.wrapping_sub(1));
            go(x + 1 < w, i + 1);
            go(z > 0, i.wrapping_sub(w));
            go(z + 1 < d, i + w);
            go(y > 0, i.wrapping_sub(w * d));
            go(y + 1 < h, i + w * d);
        }
    }
    l
}

impl<'a> Scene<'a> {
    fn new(p: &'a Plan, o: &Opts) -> Scene<'a> {
        let states = p.states();
        let skins: Vec<Skin> = states.iter().map(|s| blocks::skin(s, &o.assets)).collect();
        let mut looks = vec![];
        let mut seen: std::collections::HashMap<(u16, u8), u32> = Default::default();
        let mut cell = vec![0u32; p.cells.len()];
        for y in 0..p.size[1] {
            for z in 0..p.size[2] {
                for x in 0..p.size[0] {
                    let i = p.at(x, y, z);
                    let c = p.cells[i];
                    if Plan::empty(c) {
                        continue;
                    }
                    let q = [x as i64, y as i64, z as i64];
                    if let Some((a, b)) = &o.keep {
                        let yy = q[1] - p.ground as i64;
                        if q[0] < a[0] || q[0] > b[0] || yy < a[1] || yy > b[1] || q[2] < a[2] || q[2] > b[2] {
                            continue;
                        }
                    }
                    let s = &states[c as usize];
                    let sh = s.shape();
                    if sh == Shape::Air {
                        continue;
                    }
                    let mut con = [false; 4];
                    if matches!(sh, Shape::Fence | Shape::Wall | Shape::Pane) {
                        con = p.connections(&states, q);
                    }
                    // water below water is a full block, only the surface is lower
                    let up = p.raw([q[0], q[1] + 1, q[2]]);
                    let deep = sh == Shape::Fluid && up != VOID && states[up as usize].shape() == Shape::Fluid;
                    let bits = con.iter().enumerate().fold(0u8, |a, (k, v)| a | (*v as u8) << k) | (deep as u8) << 4;
                    cell[i] = *seen.entry((c, bits)).or_insert_with(|| {
                        let boxes = if deep { vec![[0.0, 0.0, 0.0, 16.0, 16.0, 16.0]] } else { s.boxes(con) };
                        let alpha = if !s.translucent() { 1.0 } else if s.name == "water" { 0.62 } else { 0.35 };
                        looks.push(Look { full: boxes.len() == 1 && boxes[0] == [0.0, 0.0, 0.0, 16.0, 16.0, 16.0], boxes, alpha, glow: s.light() as f32 / 15.0, skin: skins[c as usize].clone() });
                        looks.len() as u32
                    });
                }
            }
        }
        let light = o.night.then(|| light(p, &states));
        Scene { p, looks, cell, light }
    }

    fn look(&self, c: [i32; 3]) -> Option<&Look> {
        let s = self.p.size;
        if c[0] < 0 || c[1] < 0 || c[2] < 0 || c[0] >= s[0] as i32 || c[1] >= s[1] as i32 || c[2] >= s[2] as i32 {
            return None;
        }
        match self.cell[self.p.at(c[0] as usize, c[1] as usize, c[2] as usize)] {
            0 => None,
            k => Some(&self.looks[k as usize - 1]),
        }
    }

    /// Walks a ray; `f(cell, look, distance, axis, enters from the low side)` returns true to stop.
    fn walk(&self, o: [f32; 3], d: [f32; 3], mut f: impl FnMut([i32; 3], &Look, f32, usize, bool) -> bool) {
        let s = self.p.size.map(|v| v as f32);
        let (mut t0, mut t1) = (0.0f32, f32::MAX);
        for k in 0..3 {
            if d[k].abs() < 1e-9 {
                if o[k] < 0.0 || o[k] > s[k] {
                    return;
                }
                continue;
            }
            let (a, b) = ((0.0 - o[k]) / d[k], (s[k] - o[k]) / d[k]);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
        }
        if t0 >= t1 {
            return;
        }
        let start = [0, 1, 2].map(|k| o[k] + d[k] * (t0 + 1e-4));
        let mut c = [0, 1, 2].map(|k| (start[k].floor() as i32).clamp(0, self.p.size[k] as i32 - 1));
        let step = d.map(|v| if v > 0.0 { 1 } else { -1 });
        let inv = d.map(|v| if v.abs() < 1e-9 { f32::MAX } else { 1.0 / v });
        let mut next = [0, 1, 2].map(|k| if inv[k] == f32::MAX { f32::MAX } else { ((c[k] + (step[k] > 0) as i32) as f32 - o[k]) * inv[k] });
        loop {
            if let Some(l) = self.look(c) {
                let mut best: Option<(f32, usize)> = None;
                for b in &l.boxes {
                    let (mut a0, mut a1, mut ax) = (0.0f32, f32::MAX, 3);
                    let mut miss = false;
                    for k in 0..3 {
                        let (lo, hi) = (c[k] as f32 + b[k] / 16.0, c[k] as f32 + b[k + 3] / 16.0);
                        if inv[k] == f32::MAX {
                            miss |= o[k] < lo || o[k] > hi;
                            continue;
                        }
                        let (p, q) = ((lo - o[k]) * inv[k], (hi - o[k]) * inv[k]);
                        let (p, q) = (p.min(q), p.max(q));
                        if p > a0 {
                            a0 = p;
                            ax = k;
                        }
                        a1 = a1.min(q);
                    }
                    if !miss && a0 <= a1 && ax < 3 && best.is_none_or(|x| a0 < x.0) {
                        best = Some((a0, ax));
                    }
                }
                if let Some((t, ax)) = best
                    && f(c, l, t, ax, d[ax] > 0.0)
                {
                    return;
                }
            }
            let k = if next[0] < next[1] { if next[0] < next[2] { 0 } else { 2 } } else if next[1] < next[2] { 1 } else { 2 };
            c[k] += step[k];
            if c[k] < 0 || c[k] >= self.p.size[k] as i32 {
                return;
            }
            next[k] += inv[k].abs();
        }
    }

    fn full(&self, c: [i32; 3]) -> bool {
        self.look(c).is_some_and(|l| l.full && l.alpha == 1.0)
    }

    fn shade(&self, c: [i32; 3], l: &Look, h: [f32; 3], ax: usize, low: bool) -> [f32; 3] {
        let (u, v) = [(2, 1), (0, 2), (0, 1)][ax];
        let (fu, fv) = ((h[u] - c[u] as f32).clamp(0.0, 0.999), (h[v] - c[v] as f32).clamp(0.0, 0.999));
        let face = if ax == 1 { if low { 2 } else { 0 } } else { 1 };
        let mut rgb = l.skin.rgb[face].map(|v| v as f32);
        if let Some(t) = &l.skin.tex[face] {
            let n = t.w.min(t.h) as f32;
            let ty = if ax == 1 { fv } else { 1.0 - fv - 1e-4 };
            let p = t.get((fu * n) as i64, (ty * n) as i64);
            if p[3] > 20 {
                rgb = [p[0] as f32, p[1] as f32, p[2] as f32];
            }
        } else {
            // a hint of texture and a fine joint, so single blocks can be counted
            let g = crate::noise::hash(&[(h[0] * 16.0) as i64, (h[1] * 16.0) as i64, (h[2] * 16.0) as i64]) as f32;
            let joint = fu.min(1.0 - fu).min(fv).min(1.0 - fv) < 0.035;
            let k = 1.0 + (g - 0.5) * 0.09 - if joint && l.full { 0.07 } else { 0.0 };
            rgb = rgb.map(|v| v * k);
        }
        let mut n = [0.0f32; 3];
        n[ax] = if low { -1.0 } else { 1.0 };
        // soft corners: how many of the neighbours in front of the face are blocked
        let mut ao = 1.0;
        if l.full {
            let mut f = c;
            f[ax] += if low { -1 } else { 1 };
            let at = |du: i32, dv: i32| {
                let mut q = f;
                q[u] += du;
                q[v] += dv;
                self.full(q) as u8 as f32
            };
            let (su, sv) = (if fu > 0.5 { 1 } else { -1 }, if fv > 0.5 { 1 } else { -1 });
            let (wu, wv) = ((fu - 0.5).abs() * 2.0, (fv - 0.5).abs() * 2.0);
            let (a, b, e) = (at(su, 0), at(0, sv), at(su, sv));
            ao -= 0.38 * (a * wu * wu + b * wv * wv + e * (1.0 - a.max(b)) * wu * wv).min(1.2);
        }
        if l.glow > 0.5 {
            return rgb.map(|v| (v * 1.15 + 25.0).min(255.0));
        }
        let front = [h[0] + n[0] * 0.02, h[1] + n[1] * 0.02, h[2] + n[2] * 0.02];
        if let Some(lt) = &self.light {
            let q = front.map(|v| v.floor() as i32);
            let s = self.p.size;
            let v = if (0..3).all(|k| q[k] >= 0 && q[k] < s[k] as i32) { lt[self.p.at(q[0] as usize, q[1] as usize, q[2] as usize)] } else { 0 };
            let b = (v as f32 / 15.0).powf(1.4);
            let m = 0.13 * (0.6 + 0.4 * n[1].max(0.0));
            return [rgb[0] * (b * 1.0 + m) * ao, rgb[1] * (b * 0.88 + m * 1.1) * ao, rgb[2] * (b * 0.68 + m * 1.5) * ao];
        }
        let dir = n[0] * SUN[0] + n[1] * SUN[1] + n[2] * SUN[2];
        let mut sun = dir.max(0.0);
        if sun > 0.0 {
            self.walk(front, SUN, |_, l, _, _, _| {
                sun *= if l.alpha < 1.0 { 0.75 } else { 0.0 };
                sun == 0.0
            });
        }
        let sky = 0.64 + 0.12 * n[1] + 0.04 * n[0];
        [rgb[0] * (sky + sun * 0.62) * ao, rgb[1] * (sky + sun * 0.6) * ao, rgb[2] * (sky * 1.05 + sun * 0.52) * ao]
    }

    fn pixel(&self, o: [f32; 3], d: [f32; 3], back: [f32; 3]) -> ([f32; 3], bool) {
        let (mut out, mut rest, mut hit) = ([0.0f32; 3], 1.0f32, false);
        let mut last = u32::MAX;
        self.walk(o, d, |c, l, t, ax, low| {
            let h = [0, 1, 2].map(|k| o[k] + d[k] * t);
            hit = true;
            let id = self.cell[self.p.at(c[0] as usize, c[1] as usize, c[2] as usize)];
            // inside one body of water or glass only the first surface counts, then it gets denser
            let a = if l.alpha == 1.0 { 1.0 } else if id == last { 0.12 } else { l.alpha };
            last = id;
            let s = self.shade(c, l, h, ax, low);
            (0..3).for_each(|k| out[k] += s[k] * rest * a);
            rest *= 1.0 - a;
            rest < 0.02
        });
        (0..3).for_each(|k| out[k] += back[k] * rest);
        (out, hit)
    }
}

pub fn render(p: &Plan, o: &Opts) -> Result<Image> {
    ensure!((16..=8192).contains(&o.width) && (16..=8192).contains(&o.height), "Bildgrösse 16..8192");
    let sc = Scene::new(p, o);
    let (f, r, u) = o.cam.basis();
    let to = |v: [f64; 3]| v.map(|x| x as f32);
    let (f, r, u) = (to(f), to(r), to(u));
    let dot = |a: [f32; 3], b: [f32; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    // fit to what is really there, not to the empty box
    let (mut lo, mut hi) = ([f32::MAX; 3], [f32::MIN; 3]);
    for y in 0..p.size[1] {
        for z in 0..p.size[2] {
            for x in 0..p.size[0] {
                if sc.cell[p.at(x, y, z)] != 0 {
                    for (k, v) in [x, y, z].into_iter().enumerate() {
                        lo[k] = lo[k].min(v as f32);
                        hi[k] = hi[k].max(v as f32 + 1.0);
                    }
                }
            }
        }
    }
    ensure!(lo[0] < hi[0], "der Plan (oder der gewählte Ausschnitt) ist leer");
    let mut ext = [f32::MAX, f32::MIN, f32::MAX, f32::MIN];
    for k in 0..8 {
        let c = [0, 1, 2].map(|a| if k >> a & 1 == 0 { lo[a] } else { hi[a] });
        let (a, b) = (dot(c, r), dot(c, u));
        ext = [ext[0].min(a), ext[1].max(a), ext[2].min(b), ext[3].max(b)];
    }
    let (w, h) = (o.width, o.height);
    let scale = ((w as f32 * 0.95) / (ext[1] - ext[0])).min((h as f32 * 0.95) / (ext[3] - ext[2])) * o.cam.zoom as f32;
    let (mu, mv) = match o.cam.center {
        Some(c) => {
            let c = [c[0] as f32 + 0.5, (c[1] + p.ground as f64) as f32 + 0.5, c[2] as f32 + 0.5];
            (dot(c, r), dot(c, u))
        }
        None => ((ext[0] + ext[1]) / 2.0, (ext[2] + ext[3]) / 2.0),
    };
    let far = p.size.iter().sum::<usize>() as f32 * 2.0;
    let mid = [0, 1, 2].map(|k| p.size[k] as f32 / 2.0);
    let fm = dot(mid, f) - far;
    let aa = o.aa.clamp(1, 4);
    let mut rgb = vec![0u8; (w * h * 3) as usize];
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(16);
    let rows = (h as usize).div_ceil(threads * 4).max(1);
    let jobs = std::sync::Mutex::new(rgb.chunks_mut(rows * w as usize * 3).enumerate());
    let sc = &sc;
    std::thread::scope(|s| {
        for _ in 0..threads {
            let jobs = &jobs;
            s.spawn(move || {
                loop {
                    let Some((n, chunk)) = jobs.lock().unwrap().next() else { return };
                    for (i, px) in chunk.chunks_mut(3).enumerate() {
                        let (x, y) = ((i % w as usize) as f32, (n * rows + i / w as usize) as f32);
                        let g = y / h as f32;
                        let back = if o.night { [16.0 + 10.0 * g, 19.0 + 11.0 * g, 34.0 + 16.0 * g] } else { [178.0 + 44.0 * g, 200.0 + 30.0 * g, 224.0 + 12.0 * g] };
                        let mut sum = [0.0f32; 3];
                        for sy in 0..aa {
                            for sx in 0..aa {
                                let a = mu + (x + (sx as f32 + 0.5) / aa as f32 - w as f32 / 2.0) / scale;
                                let b = mv - (y + (sy as f32 + 0.5) / aa as f32 - h as f32 / 2.0) / scale;
                                let org = [0, 1, 2].map(|k| r[k] * a + u[k] * b + f[k] * fm);
                                let c = sc.pixel(org, f, back).0;
                                (0..3).for_each(|k| sum[k] += c[k]);
                            }
                        }
                        let k = 1.0 / (aa * aa) as f32;
                        (0..3).for_each(|q| px[q] = (sum[q] * k).clamp(0.0, 255.0) as u8);
                    }
                }
            });
        }
    });
    Ok(Image { w, h, rgb, bone: vec![], alpha: None })
}

/// Several pictures side by side.
pub fn sheet(p: &Plan, cams: &[Camera], cols: u32, tile: (u32, u32), o: &Opts) -> Result<Image> {
    let cols = cols.clamp(1, cams.len() as u32);
    let rows = (cams.len() as u32).div_ceil(cols);
    let (w, h) = (cols * tile.0, rows * tile.1);
    ensure!(w as u64 * h as u64 <= 64_000_000, "Blatt {w}x{h} ist zu gross");
    let mut rgb = vec![0u8; (w * h * 3) as usize];
    for (i, c) in cams.iter().enumerate() {
        let one = Opts { width: tile.0, height: tile.1, aa: o.aa, night: o.night, assets: o.assets.clone(), keep: o.keep, cam: c.clone() };
        let img = render(p, &one)?;
        let (x0, y0) = (i as u32 % cols * tile.0, i as u32 / cols * tile.1);
        for y in 0..tile.1 {
            let a = ((y * tile.0) * 3) as usize;
            let b = (((y0 + y) * w + x0) * 3) as usize;
            rgb[b..b + tile.0 as usize * 3].copy_from_slice(&img.rgb[a..a + tile.0 as usize * 3]);
        }
    }
    Ok(Image { w, h, rgb, bone: vec![], alpha: None })
}

/// A cut as text: one character per block, with a legend. `axis` 1 = floor plan at height `at`,
/// 0 and 2 = vertical cuts at that x or z.
pub fn cut(p: &Plan, axis: usize, at: i64) -> Result<String> {
    let g = p.ground as i64;
    let max = [p.size[0] as i64 - 1, p.size[1] as i64 - 1 - g, p.size[2] as i64 - 1];
    let min = if axis == 1 { -g } else { 0 };
    ensure!(at >= min && at <= max[axis], "Schnitt {at} liegt ausserhalb ({min}..{})", max[axis]);
    let (cols, rows): (Vec<i64>, Vec<i64>) = match axis {
        1 => ((0..=max[0]).collect(), (0..=max[2]).collect()),
        0 => ((0..=max[2]).collect(), (-g..=max[1]).rev().collect()),
        _ => ((0..=max[0]).collect(), (-g..=max[1]).rev().collect()),
    };
    let pos = |c: i64, r: i64| match axis {
        1 => [c, at, r],
        0 => [at, r, c],
        _ => [c, r, at],
    };
    const GLYPHS: &str = "#abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789%&+*=<>/^$!?";
    let mut count: std::collections::HashMap<String, usize> = Default::default();
    let short = |id: u16| p.palette[id as usize].split('[').next().unwrap().trim_start_matches("minecraft:").to_string();
    for r in &rows {
        for c in &cols {
            let q = pos(*c, *r);
            let id = p.get(q[0], q[1], q[2]);
            if !Plan::empty(id) {
                *count.entry(short(id)).or_default() += 1;
            }
        }
    }
    let mut names: Vec<_> = count.into_iter().collect();
    names.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let glyph: std::collections::HashMap<&str, char> = names.iter().zip(GLYPHS.chars().chain(std::iter::repeat('@'))).map(|((n, _), g)| (n.as_str(), g)).collect();
    let mut s = format!("Schnitt {}={at} · nach rechts {}, {}\n", ["x", "y", "z"][axis], if axis == 0 { "z" } else { "x" }, if axis == 1 { "nach unten z (Süden)" } else { "nach oben y" });
    let ruler: String = cols.iter().map(|c| if c % 10 == 0 { char::from_digit((c / 10 % 10) as u32, 10).unwrap() } else if c % 5 == 0 { '\'' } else { ' ' }).collect();
    s.push_str(&format!("     {}\n", ruler.trim_end()));
    for r in &rows {
        let line: String = cols
            .iter()
            .map(|c| {
                let q = pos(*c, *r);
                match p.get(q[0], q[1], q[2]) {
                    VOID => ' ',
                    0 => '·',
                    id => glyph[short(id).as_str()],
                }
            })
            .collect();
        s.push_str(&format!("{r:>4} {}\n", line.trim_end()));
    }
    s.push_str("· Luft, leer = Welt bleibt\n");
    for (n, k) in &names {
        s.push_str(&format!("{} {n} ({k})\n", glyph[n.as_str()]));
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn opts(cam: Camera) -> Opts {
        Opts { width: 64, height: 64, aa: 1, night: false, assets: vec![], keep: None, cam }
    }

    fn house() -> Plan {
        crate::bau::compile("plan t size 9 8 9\nbox 0 0 0 8 0 8 red_wool\nbox 0 1 0 8 4 0 blue_wool\nput 4 1 4 torch\nput 2 1 4 oak_stairs[facing=east]", std::path::Path::new(".")).unwrap()
    }

    #[test]
    fn views_show_the_right_side() {
        let p = house();
        let mid = |i: &Image, x: u32, y: u32| {
            let k = ((y * i.w + x) * 3) as usize;
            [i.rgb[k], i.rgb[k + 1], i.rgb[k + 2]]
        };
        let n = render(&p, &opts(Camera::new(0.0, 0.0))).unwrap();
        let c = mid(&n, 32, 28);
        assert!(c[2] > c[0], "{c:?}");
        let t = render(&p, &opts(Camera::new(0.0, 90.0))).unwrap();
        let c = mid(&t, 10, 40);
        assert!(c[0] > c[2], "{c:?}");
        // cut away the wall: from the north one now looks over the floor
        let mut o = opts(Camera::new(0.0, 30.0));
        o.keep = Some(([0, -9, 1], [8, 9, 8]));
        let c = mid(&render(&p, &o).unwrap(), 10, 30);
        assert!(c[0] > c[2], "{c:?}");
    }

    #[test]
    fn night_is_dark_except_near_lamps() {
        let p = house();
        let l = light(&p, &p.states());
        assert_eq!(l[p.at(4, 1, 4)], 14);
        assert_eq!(l[p.at(5, 1, 4)], 13);
        assert_eq!(l[p.at(4, 0, 4)], 0);
        let mut o = opts(Camera::new(20.0, 60.0));
        o.night = true;
        assert!(render(&p, &o).is_ok());
    }

    #[test]
    fn text_cut_has_a_legend() {
        let s = cut(&house(), 1, 1).unwrap();
        assert!(s.contains("# blue_wool (9)") && s.contains("torch (1)"), "{s}");
        assert!(cut(&house(), 1, 99).is_err());
    }
}
