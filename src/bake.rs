//! Baking into the texture (Blockbench "Bakery"/AO plugins, the dragon's `ao_pass.py`):
//! ambient occlusion from all cubes, and a soft top light. Works on any texture layout
//! (box UV and per-face UV). Faces that share texels (mirrored limbs) get the average.

use crate::geom::{self, add, scale, sub, Caster};
use crate::model::Model;
use crate::render::Pose;
use crate::texture::Texture;

#[derive(Clone, Debug)]
pub struct AoOpts {
    /// 0..1, how dark fully covered texels get
    pub strength: f64,
    /// model pixels a ray looks for occluders
    pub reach: f64,
    pub rays: usize,
    /// multiplies the occlusion before clamping (dragon pipeline: 0.8)
    pub gain: f64,
    /// skip faces of cubes thinner than this (wing membranes, 0-thick planes)
    pub skip_thin: f64,
    /// 0..1 extra light from above (top faces brighter, bottoms darker), baked in
    pub top_light: f64,
}

impl Default for AoOpts {
    fn default() -> Self {
        AoOpts { strength: 0.5, reach: 2.5, rays: 24, gain: 0.8, skip_thin: 0.05, top_light: 0.0 }
    }
}

pub struct BakeReport {
    pub texels: usize,
    pub mean_dark: f64,
}

/// Darkens `tex` in place. Glowing texels and transparent texels stay unchanged.
pub fn ambient_occlusion(m: &Model, tex: &mut Texture, o: &AoOpts) -> BakeReport {
    let pose = Pose::new();
    let caster = Caster::new(m, &pose, 0.02);
    let quads = geom::quads(m, &pose);
    let hemi = geom::hemisphere(o.rays.max(4));
    let (sx, sy) = (tex.w as f64 / m.tex_w.max(1) as f64, tex.h as f64 / m.tex_h.max(1) as f64);
    let n = (tex.w * tex.h) as usize;
    let mut acc = vec![0f64; n];
    let mut cnt = vec![0f64; n];
    for q in &quads {
        let c = &m.bones[q.bone].cubes[q.cube];
        if c.size.iter().any(|s| s.abs() < o.skip_thin) || geom::len(q.n) < 0.5 || q.uv.is_none() {
            continue;
        }
        let (t1, t2) = geom::basis(q.n);
        let dirs: Vec<_> = hemi.iter().map(|h| add(add(scale(t1, h[0]), scale(t2, h[1])), scale(q.n, h[2]))).collect();
        let fc = scale(add(add(q.p[0], q.p[1]), add(q.p[2], q.p[3])), 0.25);
        let fr = geom::len(sub(q.p[2], q.p[0])) / 2.0;
        let cands: Vec<usize> = caster
            .near(fc, o.reach + fr)
            .into_iter()
            .filter(|&i| caster.owner(i) != (q.bone, q.cube))
            .collect();
        let up = q.n[1];
        geom::each_texel(q, sx, sy, |tx, ty, p, _, _| {
            if tx < 0 || ty < 0 || tx >= tex.w as i64 || ty >= tex.h as i64 {
                return;
            }
            let start = add(p, scale(q.n, 0.03));
            let mut occ = 0.0;
            if !cands.is_empty() {
                for d in &dirs {
                    if let Some(t) = caster.hit(&cands, start, *d, o.reach) {
                        occ += 1.0 - t / o.reach;
                    }
                }
                occ /= dirs.len() as f64;
            }
            let mut f = 1.0 - o.strength * (occ * o.gain).clamp(0.0, 1.0);
            if o.top_light > 0.0 {
                f *= 1.0 + o.top_light * 0.25 * up;
            }
            let i = (ty as u32 * tex.w + tx as u32) as usize;
            acc[i] += f;
            cnt[i] += 1.0;
        });
    }
    let mut texels = 0;
    let mut dark = 0.0;
    for i in 0..n {
        if cnt[i] == 0.0 || tex.rgba[i * 4 + 3] == 0 {
            continue;
        }
        if !tex.emit.is_empty() && tex.emit[i] > 0 {
            continue;
        }
        let f = acc[i] / cnt[i];
        for c in 0..3 {
            tex.rgba[i * 4 + c] = (tex.rgba[i * 4 + c] as f64 * f).round().clamp(0.0, 255.0) as u8;
        }
        texels += 1;
        dark += 1.0 - f;
    }
    BakeReport { texels, mean_dark: if texels > 0 { dark / texels as f64 } else { 0.0 } }
}
