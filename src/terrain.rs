//! Landscapes: height fields from noise, water erosion, block layers, caves and sky islands.
//! The same height field can also leave as a 16-bit image for Unreal, Unity, Godot or Blender.

use std::collections::BTreeMap;

use anyhow::{ensure, Result};

use crate::noise::{fbm2, hash, noise3, ridge2};
use crate::plan::{Plan, AIR};
use crate::texture::Texture;

pub const KINDS: &[&str] = &["plains", "hills", "alpine", "mesa", "canyon", "dunes", "volcano", "crater", "islands", "floating", "cavern"];

#[derive(Clone, Debug)]
pub struct Opts {
    pub kind: String,
    pub seed: i64,
    /// lowest ground height (plan y)
    pub base: f64,
    /// height difference between valley and summit; 0 = fit the plan
    pub height: f64,
    /// width of the large forms in blocks
    pub scale: f64,
    /// 0 = none, 1 = normal: water carves valleys and lays down sediment
    pub erosion: f64,
    pub sea: Option<i64>,
    /// 0..1
    pub caves: f64,
    pub snow: Option<i64>,
    /// `top`, `under`, `rock`, `steep`, `beach`, `fluid`
    pub layers: BTreeMap<String, String>,
    /// grey image that replaces the noise
    pub map: Option<Texture>,
}

impl Opts {
    pub fn preset(kind: &str) -> Option<Opts> {
        if !KINDS.contains(&kind) {
            return None;
        }
        let green = [("top", "grass_block"), ("under", "dirt"), ("rock", "stone*6|andesite*2|tuff"), ("steep", "stone*4|andesite*2"), ("beach", "sand"), ("fluid", "water")];
        let (scale, erosion, change): (f64, f64, &[(&str, &str)]) = match kind {
            "plains" => (70.0, 0.3, &[]),
            "hills" => (60.0, 1.0, &[]),
            "alpine" => (90.0, 1.5, &[("steep", "stone*5|andesite*2|gravel")]),
            "mesa" => (80.0, 0.4, &[("top", "red_sand*3|coarse_dirt"), ("under", "red_sandstone"), ("rock", "bands"), ("steep", "bands"), ("beach", "red_sand")]),
            "canyon" => (90.0, 0.8, &[("top", "coarse_dirt*2|red_sand"), ("under", "terracotta"), ("rock", "bands"), ("steep", "bands"), ("beach", "gravel")]),
            "dunes" => (46.0, 0.0, &[("top", "sand"), ("under", "sand"), ("rock", "sandstone"), ("steep", "sand")]),
            "volcano" => (60.0, 0.25, &[("top", "basalt*3|blackstone*2|tuff"), ("under", "basalt"), ("rock", "blackstone*2|basalt"), ("steep", "blackstone*3|basalt"), ("beach", "gravel")]),
            "crater" => (50.0, 0.5, &[]),
            "islands" => (60.0, 0.8, &[]),
            "floating" => (46.0, 0.0, &[("rock", "stone*5|andesite*2|mossy_cobblestone")]),
            _ => (34.0, 0.0, &[("top", "stone*3|tuff"), ("under", "stone"), ("rock", "deepslate*3|tuff"), ("steep", "stone"), ("beach", "gravel")]),
        };
        let mut layers: BTreeMap<String, String> = green.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect();
        layers.extend(change.iter().map(|(a, b)| (a.to_string(), b.to_string())));
        Some(Opts { kind: kind.into(), seed: 1, base: 4.0, height: 0.0, scale, erosion, sea: None, caves: 0.0, snow: None, layers, map: None })
    }
}

/// Height field in 0..1, `w`×`d`, row by row (z, then x).
pub fn heights(o: &Opts, w: usize, d: usize) -> Vec<f64> {
    if let Some(m) = &o.map {
        // the image is stretched over the whole area
        let at = |x: f64, z: f64| {
            let c = m.get(x as i64, z as i64);
            (c[0] as f64 * 0.299 + c[1] as f64 * 0.587 + c[2] as f64 * 0.114) / 255.0
        };
        return grid(w, d, |x, z| {
            let (u, v) = (x / (w.max(2) - 1) as f64 * (m.w - 1) as f64, z / (d.max(2) - 1) as f64 * (m.h - 1) as f64);
            let (iu, iv) = (u.floor(), v.floor());
            let (fu, fv) = (u - iu, v - iv);
            let (ju, jv) = ((iu + 1.0).min(m.w as f64 - 1.0), (iv + 1.0).min(m.h as f64 - 1.0));
            let a = at(iu, iv) * (1.0 - fu) + at(ju, iv) * fu;
            let b = at(iu, jv) * (1.0 - fu) + at(ju, jv) * fu;
            a * (1.0 - fv) + b * fv
        });
    }
    let (s, seed) = (o.scale, o.seed);
    let (cx, cz) = ((w - 1) as f64 / 2.0, (d - 1) as f64 / 2.0);
    let half = cx.min(cz).max(1.0);
    let warp = |x: f64, z: f64, k: f64| (x + fbm2(x / s, z / s, 3, seed + 50) * s * k, z + fbm2(x / s, z / s, 3, seed + 60) * s * k);
    let ss = |a: f64, b: f64, v: f64| {
        let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    };
    let mut h = grid(w, d, |x, z| {
        let r = (x - cx).hypot(z - cz) / half;
        let (wx, wz) = warp(x, z, 0.35);
        let n = fbm2(wx / s, wz / s, 5, seed) * 0.5 + 0.5;
        match o.kind.as_str() {
            "plains" => n * 0.7 + 0.15 * (fbm2(x / 14.0, z / 14.0, 2, seed + 3) * 0.5 + 0.5),
            "alpine" => {
                let rg = ridge2(wx / (s * 1.2), wz / (s * 1.2), 5, seed + 7);
                let mask = ss(0.3, 0.7, n);
                n * 0.35 + rg * (0.25 + 0.75 * mask) * 0.85
            }
            "mesa" => {
                let t = ss(0.44, 0.56, n) * 0.55 + ss(0.62, 0.7, n) * 0.35;
                t + 0.1 * (fbm2(x / 12.0, z / 12.0, 3, seed + 4) * 0.5 + 0.5)
            }
            "canyon" => {
                let river = (fbm2(wx / (s * 1.4), wz / (s * 1.4), 3, seed + 21) * 2.2).abs();
                // walls step down in three terraces
                let t = ss(0.06, 0.16, river) * 0.4 + ss(0.24, 0.32, river) * 0.3 + ss(0.42, 0.5, river) * 0.2;
                t + 0.1 * n
            }
            "dunes" => {
                let v = (x * 0.8 + z * 0.45 + fbm2(x / s, z / s, 3, seed) * s * 0.9) / (s * 0.55);
                let f = v.rem_euclid(1.0);
                // long windward slope, short slip face
                let ridge = if f < 0.7 { ss(0.0, 0.7, f) } else { 1.0 - ss(0.7, 1.0, f) };
                ridge * (0.45 + 0.4 * n) + 0.2 * n
            }
            "volcano" => {
                let rr = r + 0.09 * fbm2(x / 18.0, z / 18.0, 3, seed);
                let gully = 0.06 * ridge2((z - cz).atan2(x - cx) * 3.0, rr * 1.5, 3, seed + 5);
                let cone = (1.0 - rr / 0.95).max(0.0).powf(1.55) * 1.25 - gully * ss(0.12, 0.35, rr);
                let bowl = 0.46 + 0.05 * n;
                (if rr < 0.2 { cone.min(bowl + ss(0.1, 0.2, rr) * 0.5) } else { cone }) + 0.1 * n
            }
            "crater" => {
                let rr = r + 0.05 * fbm2(x / 16.0, z / 16.0, 3, seed);
                let rim = (-((rr - 0.55) / 0.11).powi(2)).exp() * 0.55;
                let floor = 0.45 * ss(0.3, 0.55, rr);
                0.12 * n + rim + floor - 0.12 * ss(0.62, 0.95, rr) + 0.12 * (-(rr / 0.09).powi(2)).exp()
            }
            "islands" => {
                // the sea closes in towards the border
                let v = (n - 0.5) * 1.9 + 0.62 - 0.55 * ss(0.35, 1.0, r);
                let rg = ridge2(wx / s, wz / s, 4, seed + 7);
                v * 0.7 + rg * 0.4 * ss(0.55, 0.95, v)
            }
            "hills" => n.powf(1.2),
            _ => n,
        }
    });
    normalize(&mut h);
    if o.erosion > 0.0 {
        erode(&mut h, w, d, o);
        normalize(&mut h);
    }
    h
}

fn grid(w: usize, d: usize, f: impl Fn(f64, f64) -> f64) -> Vec<f64> {
    (0..w * d).map(|i| f((i % w) as f64, (i / w) as f64)).collect()
}

fn normalize(h: &mut [f64]) {
    let (a, b) = h.iter().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(*v), b.max(*v)));
    let k = 1.0 / (b - a).max(1e-9);
    h.iter_mut().for_each(|v| *v = (*v - a) * k);
}

/// Rain drops run downhill, pick up soil on steep ground and drop it where it gets flat.
fn erode(h: &mut [f64], w: usize, d: usize, o: &Opts) {
    if w < 4 || d < 4 {
        return;
    }
    // work on real proportions: 0..1 stands for the scale of the big forms
    let relief = o.scale * 0.6;
    h.iter_mut().for_each(|v| *v *= relief);
    let sample = |h: &[f64], x: f64, z: f64| -> (f64, f64, f64) {
        let (ix, iz) = (x as usize, z as usize);
        let (fx, fz) = (x - ix as f64, z - iz as f64);
        let i = iz * w + ix;
        let (a, b, c, e) = (h[i], h[i + 1], h[i + w], h[i + w + 1]);
        let gx = (b - a) * (1.0 - fz) + (e - c) * fz;
        let gz = (c - a) * (1.0 - fx) + (e - b) * fx;
        (a * (1.0 - fx) * (1.0 - fz) + b * fx * (1.0 - fz) + c * (1.0 - fx) * fz + e * fx * fz, gx, gz)
    };
    let drops = ((w * d) as f64 * 0.45 * o.erosion).min(4e6) as i64;
    for n in 0..drops {
        let r = |k: i64| hash(&[n, k, o.seed, 99]);
        let (mut x, mut z) = (r(0) * (w - 2) as f64, r(1) * (d - 2) as f64);
        let (mut dx, mut dz, mut speed, mut water, mut soil) = (0.0, 0.0, 1.0f64, 1.0f64, 0.0f64);
        for _ in 0..60 {
            let (ix, iz) = (x as usize, z as usize);
            let (fx, fz) = (x - ix as f64, z - iz as f64);
            let (old, gx, gz) = sample(h, x, z);
            dx = dx * 0.1 - gx * 0.9;
            dz = dz * 0.1 - gz * 0.9;
            let l = f64::hypot(dx, dz);
            if l < 1e-6 {
                break;
            }
            dx /= l;
            dz /= l;
            let (nx, nz) = (x + dx, z + dz);
            if nx < 0.0 || nz < 0.0 || nx >= (w - 1) as f64 || nz >= (d - 1) as f64 {
                break;
            }
            let diff = sample(h, nx, nz).0 - old;
            let cap = (-diff).max(0.01) * speed * water * 4.0;
            let i = iz * w + ix;
            let share = [(i, (1.0 - fx) * (1.0 - fz)), (i + 1, fx * (1.0 - fz)), (i + w, (1.0 - fx) * fz), (i + w + 1, fx * fz)];
            if soil > cap || diff > 0.0 {
                let drop = if diff > 0.0 { diff.min(soil) } else { (soil - cap) * 0.3 };
                soil -= drop;
                share.iter().for_each(|(k, s)| h[*k] += drop * s);
            } else {
                // all water leaves over the border: without this it digs deep notches there
                let rim = ix.min(iz).min(w - 1 - ix).min(d - 1 - iz) as f64;
                let take = ((cap - soil) * 0.3).min(-diff) * (rim / 10.0).min(1.0);
                soil += take;
                // spread over a small neighbourhood, otherwise the drops cut needle-thin gullies
                for oz in -1i64..=1 {
                    for ox in -1i64..=1 {
                        let (qx, qz) = (ix as i64 + ox, iz as i64 + oz);
                        if qx >= 0 && qz >= 0 && qx < w as i64 && qz < d as i64 {
                            let k = [0.25, 0.125, 0.0625][(ox.abs() + oz.abs()) as usize];
                            h[qz as usize * w + qx as usize] -= take * k;
                        }
                    }
                }
            }
            speed = (speed * speed - diff * 4.0).max(0.0).sqrt().min(6.0);
            water *= 0.98;
            x = nx;
            z = nz;
        }
    }
    h.iter_mut().for_each(|v| *v /= relief);
}

/// Builds the landscape into the plan (replaces everything in it).
pub fn fill(p: &mut Plan, o: &Opts) -> Result<()> {
    let [w, h, d] = p.size;
    let g = p.ground as f64;
    let top = h as f64 - 1.0 - g;
    ensure!(o.base >= -g && o.base <= top, "base {} liegt ausserhalb der Plan-Höhe ({}..{})", o.base, -g, top);
    // leave head room for trees and buildings
    let rise = if o.height > 0.0 {
        o.height
    } else {
        let room = (top - o.base - 8.0).max(1.0);
        // steeper than this and the forms turn into needles
        room.min(match o.kind.as_str() {
            "plains" => 6.0,
            "dunes" => 12.0,
            "hills" => 28.0,
            "crater" => o.scale * 0.45,
            "volcano" => o.scale * 0.9,
            "floating" | "cavern" => 90.0,
            _ => o.scale * 0.6,
        })
    };
    ensure!(o.base + rise <= top + 0.5, "base {} + height {} passt nicht unter die Plan-Höhe {}", o.base, rise, top);
    let mut mix = |k: &str| -> Result<Vec<(u16, f64)>> {
        let t = &o.layers[k];
        if t == "bands" {
            return Ok(vec![]);
        }
        crate::bau::weights(t).into_iter().map(|(n, k)| Ok((p.id(&n)?, k))).collect()
    };
    let (m_top, m_under, m_rock, m_steep, m_beach, m_fluid) = (mix("top")?, mix("under")?, mix("rock")?, mix("steep")?, mix("beach")?, mix("fluid")?);
    let bands: Vec<u16> = ["terracotta", "orange_terracotta", "terracotta", "red_terracotta", "terracotta", "white_terracotta", "brown_terracotta", "orange_terracotta", "yellow_terracotta"]
        .iter()
        .map(|b| p.id(b))
        .collect::<Result<_>>()?;
    let (snow, dirt, lava) = (p.id("snow_block")?, p.id("dirt")?, p.id("lava")?);
    let grass_top = p.palette.get(m_top.first().map_or(0, |t| t.0) as usize).is_some_and(|s| s == "minecraft:grass_block");
    let pick = |m: &[(u16, f64)], q: [i64; 3]| -> u16 {
        if m.is_empty() {
            let wob = fbm2(q[0] as f64 / 40.0, q[2] as f64 / 40.0, 2, o.seed + 33) * 2.0;
            return bands[(((q[1] as f64 + wob) / 1.7).floor() as i64).rem_euclid(bands.len() as i64) as usize];
        }
        if m.len() == 1 {
            return m[0].0;
        }
        let v = noise3([q[0] as f64 / 7.0, q[1] as f64 / 5.0, q[2] as f64 / 7.0], o.seed + 41) + 0.15 * (hash(&[q[0], q[1], q[2], o.seed]) * 2.0 - 1.0);
        let r = 0.5 + 0.5 * (v * 1.9).tanh();
        let mut s = 0.0;
        for (id, k) in m {
            s += k;
            if r < s {
                return *id;
            }
        }
        m[m.len() - 1].0
    };
    p.data.clear();
    p.cells.fill(AIR);
    let hs = heights(o, w, d);
    let gi = p.ground as i64;
    // islands without water would only be hills
    let sea = o.sea.or((o.kind == "islands" && o.map.is_none()).then_some((o.base + rise * 0.36) as i64));
    if o.kind == "floating" || o.kind == "cavern" {
        let hall = o.kind == "cavern";
        let (cx, cz) = ((w - 1) as f64 / 2.0, (d - 1) as f64 / 2.0);
        let mid = o.base + rise * if hall { 0.4 } else { 0.55 };
        let mut solid = vec![false; p.cells.len()];
        for z in 0..d {
            for x in 0..w {
                let n = hs[z * w + x];
                let r = ((x as f64 - cx) / cx.max(1.0)).hypot((z as f64 - cz) / cz.max(1.0));
                let (lo, hi) = if hall {
                    // floor and ceiling come towards each other at the edge
                    let edge = (r * 1.08 + (n - 0.5) * 0.25).clamp(0.0, 1.0);
                    let room = (1.0 - edge.powi(3)) * rise * 0.5;
                    let spike = ridge2(x as f64 / 13.0, z as f64 / 13.0, 2, o.seed + 13).powi(9) * rise * 0.45;
                    (mid - room * 0.7 + spike * 0.5 + (n - 0.5) * 3.0, mid + room - spike)
                } else {
                    let k = ((n - 0.46) * 2.4 - r.powi(4) * 0.8).clamp(0.0, 1.0);
                    if k <= 0.02 {
                        continue;
                    }
                    let hang = ridge2(x as f64 / 11.0, z as f64 / 11.0, 3, o.seed + 5);
                    (mid - k.powf(0.8) * rise * 0.45 * (0.45 + hang), mid + (k.sqrt() * 0.13 + 0.02) * rise * (0.6 + n))
                };
                for y in 0..h {
                    let yy = y as f64 - g;
                    let s = if hall { yy <= lo || yy >= hi } else { yy >= lo && yy <= hi };
                    let i = p.at(x, y, z);
                    solid[i] = s;
                }
            }
        }
        if !hall {
            crumbs(&mut solid, p, 60);
        }
        for y in 0..h {
            for z in 0..d {
                for x in 0..w {
                    let i = p.at(x, y, z);
                    let q = [x as i64, y as i64 - gi, z as i64];
                    if solid[i] {
                        let up = |k: usize| y + k < h && solid[p.at(x, y + k, z)];
                        p.cells[i] = if !up(1) && !(hall && y + 1 == h) { pick(&m_top, q) } else if !up(3) && !hall { pick(&m_under, q) } else { pick(&m_rock, q) };
                    } else if o.sea.is_some_and(|s| q[1] <= s) && hall {
                        p.cells[i] = pick(&m_fluid, q);
                    }
                }
            }
        }
        return Ok(());
    }
    let ground: Vec<i64> = hs.iter().map(|v| (o.base + v * rise).round() as i64).collect();
    let (cx, cz) = ((w - 1) as f64 / 2.0, (d - 1) as f64 / 2.0);
    let snow_line = o.snow.or((o.kind == "alpine").then_some((o.base + rise * 0.62) as i64));
    for z in 0..d {
        for x in 0..w {
            let y0 = ground[z * w + x];
            let near = |dx: i64, dz: i64| {
                let (a, b) = ((x as i64 + dx).clamp(0, w as i64 - 1), (z as i64 + dz).clamp(0, d as i64 - 1));
                ground[b as usize * w + a as usize]
            };
            let steep = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().map(|(a, b)| (near(*a, *b) - y0).abs()).max().unwrap() >= 2;
            let wet = sea.is_some_and(|s| y0 < s);
            let shore = sea.is_some_and(|s| y0 >= s - 4 && y0 <= s + (hash(&[x as i64, z as i64, 8]) * 1.6) as i64);
            let line = snow_line.map(|s| s as f64 + fbm2(x as f64 / 9.0, z as f64 / 9.0, 2, o.seed + 70) * 5.0);
            for y in 0..h as i64 {
                let q = [x as i64, y - gi, z as i64];
                let yy = q[1];
                let i = p.at(x, y as usize, z);
                if yy > y0 {
                    if sea.is_some_and(|s| yy <= s) {
                        p.cells[i] = pick(&m_fluid, q);
                    }
                    continue;
                }
                let depth = y0 - yy;
                if o.caves > 0.0 && depth > 2 && yy > -gi + 1 && !wet {
                    let f = [q[0] as f64 / 13.0, yy as f64 / 9.0, q[2] as f64 / 13.0];
                    let (a, b) = (noise3(f, o.seed + 80), noise3([f[0] + 90.0, f[1] * 1.1, f[2]], o.seed + 81));
                    if a.abs() < 0.13 * o.caves * 2.0 && b.abs() < 0.16 * o.caves * 2.0 {
                        continue;
                    }
                }
                let snowy = line.is_some_and(|l| y0 as f64 >= l);
                let ice = snowy && (!steep || line.is_some_and(|l| y0 as f64 >= l + 6.0 + 8.0 * noise3([q[0] as f64 / 5.0, yy as f64 / 5.0, q[2] as f64 / 5.0], o.seed + 71)));
                p.cells[i] = if depth < 1 + (ice && steep) as i64 * 2 && ice {
                    snow
                } else if shore && depth < 3 {
                    pick(&m_beach, q)
                } else if steep && depth < 4 {
                    pick(&m_steep, q)
                } else if depth == 0 {
                    if wet && grass_top { dirt } else { pick(&m_top, q) }
                } else if depth < 4 {
                    pick(&m_under, q)
                } else {
                    pick(&m_rock, q)
                };
            }
            if o.kind == "volcano" {
                let r = (x as f64 - cx).hypot(z as f64 - cz) / cx.min(cz).max(1.0);
                let lake = (o.base + rise * 0.72) as i64;
                if r < 0.2 {
                    (y0 + 1..=lake).for_each(|yy| p.set(x as i64, yy, z as i64, lava));
                }
            }
        }
    }
    Ok(())
}

/// Removes pieces smaller than `min` blocks.
fn crumbs(solid: &mut [bool], p: &Plan, min: usize) {
    let [w, h, d] = p.size;
    let mut seen = vec![false; solid.len()];
    for s in 0..solid.len() {
        if !solid[s] || seen[s] {
            continue;
        }
        seen[s] = true;
        let mut g = vec![s];
        let mut k = 0;
        while k < g.len() {
            let i = g[k];
            k += 1;
            let (x, z, y) = (i % w, i / w % d, i / w / d);
            for (ok, j) in [(x > 0, i.wrapping_sub(1)), (x + 1 < w, i + 1), (z > 0, i.wrapping_sub(w)), (z + 1 < d, i + w), (y > 0, i.wrapping_sub(w * d)), (y + 1 < h, i + w * d)] {
                if ok && solid[j] && !seen[j] {
                    seen[j] = true;
                    g.push(j);
                }
            }
        }
        if g.len() < min {
            g.iter().for_each(|i| solid[*i] = false);
        }
    }
}

/// 16-bit grey PNG (Unreal, Unity, Godot, Blender) from a 0..1 height field.
pub fn png16(h: &[f64], w: usize, d: usize) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut e = png::Encoder::new(&mut out, w as u32, d as u32);
    e.set_color(png::ColorType::Grayscale);
    e.set_depth(png::BitDepth::Sixteen);
    let data: Vec<u8> = h.iter().flat_map(|v| ((v.clamp(0.0, 1.0) * 65535.0).round() as u16).to_be_bytes()).collect();
    e.write_header()?.write_image_data(&data)?;
    Ok(out)
}

/// Raw little-endian 16-bit heights (`.r16`), as the Unreal landscape import reads them.
pub fn r16(h: &[f64]) -> Vec<u8> {
    h.iter().flat_map(|v| ((v.clamp(0.0, 1.0) * 65535.0).round() as u16).to_le_bytes()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_fills_the_plan_and_is_repeatable() {
        for k in KINDS {
            let mut o = Opts::preset(k).unwrap();
            o.seed = 5;
            o.caves = 0.5;
            let make = || {
                let mut p = Plan::new("t", [48, 40, 40], 2).unwrap();
                fill(&mut p, &o).unwrap();
                p
            };
            let p = make();
            let n = p.count();
            assert!(n > 1500 && n < 48 * 40 * 40, "{k}: {n}");
            assert_eq!(p.cells, make().cells, "{k}");
            for s in &p.palette {
                let s = crate::blocks::State::parse(s);
                assert!(crate::blocks::known(&s.name), "{k}: {}", s.name);
            }
        }
    }

    #[test]
    fn sea_fills_low_ground_and_heights_stay_in_range() {
        let mut o = Opts::preset("islands").unwrap();
        o.sea = Some(14);
        let mut p = Plan::new("t", [64, 48, 64], 0).unwrap();
        fill(&mut p, &o).unwrap();
        let water = (0..64 * 64).filter(|i| p.palette[p.get(i % 64, 14, i / 64) as usize].ends_with("water")).count();
        assert!(water > 300 && water < 64 * 64, "{water}");
        let h = heights(&o, 33, 17);
        assert_eq!(h.len(), 33 * 17);
        assert!(h.iter().all(|v| (0.0..=1.0).contains(v)));
        assert_eq!(r16(&h).len(), 33 * 17 * 2);
        assert!(png16(&h, 33, 17).unwrap().starts_with(&[0x89, b'P']));
    }
}
