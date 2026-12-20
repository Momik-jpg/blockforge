//! UV repacking (Blockbench "per-face UV", "auto UV", texture resolution change; the dragon's
//! `textur_hd.py` step 1): every face gets its own rect in a new atlas with `density` texels per
//! model pixel and a 1-texel bleed border against seams. The old texture is resampled into it,
//! so nothing is lost; afterwards faces can be painted in high resolution.

use crate::geom;
use crate::model::{Face, FaceUv, Model, Uv};
use crate::render::Pose;
use crate::texture::{self, Texture};

#[derive(Clone, Debug)]
pub struct RepackOpts {
    /// texels per model pixel
    pub density: f64,
    /// atlas width in texels; 0 = choose automatically (power of two, roughly square)
    pub width: u32,
    /// round the height up to a power of two (Minecraft atlases like it)
    pub pow2: bool,
    /// minimum texels per face side (stretched parts like fire need a few)
    pub min_side: u32,
}

impl Default for RepackOpts {
    fn default() -> Self {
        RepackOpts { density: 4.0, width: 0, pow2: true, min_side: 1 }
    }
}

const FACE_NAME: [(Face, &str); 6] = [
    (Face::NegZ, "north"),
    (Face::PosX, "east"),
    (Face::PosZ, "south"),
    (Face::NegX, "west"),
    (Face::PosY, "up"),
    (Face::NegY, "down"),
];

fn face_name(f: Face) -> &'static str {
    FACE_NAME.iter().find(|x| x.0 == f).map(|x| x.1).unwrap()
}

pub struct Packed {
    pub model: Model,
    pub tex: Texture,
    pub faces: usize,
}

/// Returns a new model (all cubes per-face UV, mirror baked in) and the resampled texture.
pub fn repack(m: &Model, old: &Texture, o: &RepackOpts) -> anyhow::Result<Packed> {
    let pose = Pose::new();
    let quads = geom::quads(m, &pose);
    let (osx, osy) = (old.w as f64 / m.tex_w.max(1) as f64, old.h as f64 / m.tex_h.max(1) as f64);
    // 1. sizes
    struct Slot {
        q: usize,
        w: u32,
        h: u32,
        x: u32,
        y: u32,
    }
    let mut slots = Vec::new();
    for (qi, q) in quads.iter().enumerate() {
        if q.uv.is_none() {
            continue;
        }
        let c = &m.bones[q.bone].cubes[q.cube];
        let ((ua, _), (va, _)) = texture::axes(q.face);
        let (lu, lv) = (c.size[ua].abs() + 2.0 * c.inflate, c.size[va].abs() + 2.0 * c.inflate);
        if lu < 1e-6 || lv < 1e-6 {
            continue;
        }
        let w = ((lu * o.density).round() as u32).max(o.min_side).max(1);
        let h = ((lv * o.density).round() as u32).max(o.min_side).max(1);
        slots.push(Slot { q: qi, w, h, x: 0, y: 0 });
    }
    if slots.is_empty() {
        anyhow::bail!("keine Flächen mit UV gefunden");
    }
    // 2. shelf packing, tallest first
    let area: u64 = slots.iter().map(|s| (s.w as u64 + 2) * (s.h as u64 + 2)).sum();
    let widest = slots.iter().map(|s| s.w + 2).max().unwrap_or(1);
    let width = if o.width > 0 {
        o.width.max(widest)
    } else {
        let mut w = 16u32;
        while (w as u64) * (w as u64) < area * 5 / 4 || w < widest {
            w *= 2;
        }
        w
    };
    let mut order: Vec<usize> = (0..slots.len()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(slots[i].h), std::cmp::Reverse(slots[i].w)));
    let (mut x, mut y, mut row) = (0u32, 0u32, 0u32);
    for i in order {
        let (w, h) = (slots[i].w + 2, slots[i].h + 2);
        if x + w > width {
            x = 0;
            y += row;
            row = 0;
        }
        slots[i].x = x + 1;
        slots[i].y = y + 1;
        x += w;
        row = row.max(h);
    }
    let mut height = (y + row).div_ceil(16) * 16;
    if o.pow2 {
        height = height.next_power_of_two();
    }
    // 3. new model with per-face UVs
    let mut nm = m.clone();
    nm.tex_w = width;
    nm.tex_h = height;
    nm.look.density = 1;
    nm.look.file = None;
    for b in nm.bones.iter_mut() {
        for c in b.cubes.iter_mut() {
            c.uv = Uv::PerFace(Vec::new());
            c.mirror = false;
        }
    }
    for s in &slots {
        let q = &quads[s.q];
        if let Uv::PerFace(list) = &mut nm.bones[q.bone].cubes[q.cube].uv {
            list.push(FaceUv { name: face_name(q.face).into(), uv: [s.x as f64, s.y as f64], size: [s.w as f64, s.h as f64], rotation: 0 });
        }
    }
    // keep Bedrock face order stable
    for b in nm.bones.iter_mut() {
        for c in b.cubes.iter_mut() {
            if let Uv::PerFace(list) = &mut c.uv {
                list.sort_by_key(|f| crate::model::BEDROCK_FACES.iter().position(|n| *n == f.name).unwrap_or(9));
            }
        }
    }
    // 4. resample: for every new texel find (s,t) on the face and read the old texture there
    anyhow::ensure!(
        (width as u64) * (height as u64) <= crate::texture::MAX_PIXELS,
        "Atlas {width}x{height} wäre zu gross: --density kleiner wählen"
    );
    let mut tex = Texture::new(width, height);
    let newq = geom::quads(&nm, &pose);
    let mut emit = vec![0u8; (width * height) as usize];
    let mut any_emit = false;
    for s in &slots {
        let oq = &quads[s.q];
        let Some(nq) = newq.iter().find(|n| n.bone == oq.bone && n.cube == oq.cube && n.face == oq.face) else { continue };
        let ouv = oq.uv.unwrap();
        geom::each_texel(nq, 1.0, 1.0, |tx, ty, _, ss, tt| {
            let u = ouv[0][0] + ss * (ouv[1][0] - ouv[0][0]) + tt * (ouv[3][0] - ouv[0][0]);
            let v = ouv[0][1] + ss * (ouv[1][1] - ouv[0][1]) + tt * (ouv[3][1] - ouv[0][1]);
            // stay inside the old face rect (sampling exactly on the far edge would bleed)
            let (ix, iy) = ((u * osx - 1e-6).floor() as i64, (v * osy - 1e-6).floor() as i64);
            let (rx, ry, rw, rh) = geom::texel_rect(&ouv, osx, osy);
            let ix = ix.clamp(rx, (rx + rw - 1).max(rx));
            let iy = iy.clamp(ry, (ry + rh - 1).max(ry));
            tex.set(tx, ty, old.get(ix, iy));
            if old.glows(ix, iy) {
                emit[(ty as u32 * width + tx as u32) as usize] = 1;
                any_emit = true;
            }
        });
        // bleed border: copy the outermost texels one step outwards
        let (x0, y0, w, h) = (s.x as i64, s.y as i64, s.w as i64, s.h as i64);
        for xx in x0 - 1..=x0 + w {
            let cx = xx.clamp(x0, x0 + w - 1);
            let top = tex.get(cx, y0);
            let bot = tex.get(cx, y0 + h - 1);
            tex.set(xx, y0 - 1, top);
            tex.set(xx, y0 + h, bot);
        }
        for yy in y0..y0 + h {
            let l = tex.get(x0, yy);
            let r = tex.get(x0 + w - 1, yy);
            tex.set(x0 - 1, yy, l);
            tex.set(x0 + w, yy, r);
        }
    }
    if any_emit {
        tex.emit = emit;
    }
    Ok(Packed { model: nm, tex, faces: slots.len() })
}
