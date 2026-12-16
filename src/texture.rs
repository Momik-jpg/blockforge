//! Textures: paint a box-UV texture from the colours in the `.bf`, load an existing PNG,
//! a labelled test pattern, and the per-corner UVs the previews need.
//!
//! Box-UV layout (formats.md §2.1), Bedrock names -> editor faces:
//! east = +x (the mob's right), north = -z (front), west = -x, south = +z, up = +y, down = -y.
//! Inside each rect the image is not mirrored when the face is seen from outside;
//! for side faces the top texel row is the top of the cube. A mirrored cube swaps east/west
//! and reverses u (formats.md §2.2).

use std::path::Path;

use crate::model::{Cube, Face, Model, Rgb, Uv};

#[derive(Clone, Debug, PartialEq)]
pub struct Texture {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
    /// 1 per glowing pixel (from `glow` paints and marks); empty when nothing glows
    pub emit: Vec<u8>,
}

impl Texture {
    pub fn new(w: u32, h: u32) -> Texture {
        Texture { w, h, rgba: vec![0; (w * h * 4) as usize], emit: Vec::new() }
    }

    pub fn get(&self, x: i64, y: i64) -> [u8; 4] {
        let x = x.clamp(0, self.w as i64 - 1) as usize;
        let y = y.clamp(0, self.h as i64 - 1) as usize;
        let i = (y * self.w as usize + x) * 4;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }

    pub fn glows(&self, x: i64, y: i64) -> bool {
        if self.emit.is_empty() || x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return false;
        }
        self.emit[(y as usize) * self.w as usize + x as usize] > 0
    }

    fn set_emit(&mut self, x: i64, y: i64) {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return;
        }
        if self.emit.is_empty() {
            self.emit = vec![0; (self.w * self.h) as usize];
        }
        self.emit[(y as usize) * self.w as usize + x as usize] = 1;
    }

    fn set(&mut self, x: i64, y: i64, c: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.w as i64 || y >= self.h as i64 {
            return;
        }
        let i = ((y as usize) * self.w as usize + x as usize) * 4;
        self.rgba[i..i + 4].copy_from_slice(&c);
    }

    pub fn write_png(&self, path: &Path) -> anyhow::Result<()> {
        std::fs::write(path, encode_png(self)?)?;
        Ok(())
    }

    pub fn load_png(path: &Path) -> anyhow::Result<Texture> {
        let file = std::fs::File::open(path)
            .map_err(|e| anyhow::anyhow!("Textur {} kann nicht geöffnet werden: {e}", path.display()))?;
        let mut dec = png::Decoder::new(std::io::BufReader::new(file));
        dec.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
        let mut reader = dec.read_info()?;
        let mut buf = vec![0; reader.output_buffer_size().unwrap_or(0)];
        let info = reader.next_frame(&mut buf)?;
        let (w, h) = (info.width, info.height);
        let px = &buf[..info.buffer_size()];
        let rgba: Vec<u8> = match info.color_type {
            png::ColorType::Rgba => px.to_vec(),
            png::ColorType::Rgb => px.chunks(3).flat_map(|c| [c[0], c[1], c[2], 255]).collect(),
            png::ColorType::GrayscaleAlpha => px.chunks(2).flat_map(|c| [c[0], c[0], c[0], c[1]]).collect(),
            png::ColorType::Grayscale => px.iter().flat_map(|g| [*g, *g, *g, 255]).collect(),
            png::ColorType::Indexed => anyhow::bail!("indizierte PNG nach Expand unerwartet"),
        };
        Ok(Texture { w, h, rgba, emit: Vec::new() })
    }
}

/// Texel rect [u0, v0, width, height] and the axes that run along u and v:
/// (axis, increases_with_axis).
struct FaceMap {
    rect: [f64; 4],
    u: (usize, bool),
    v: (usize, bool),
}

/// Integer rect with positive size (per-face UV sizes may be negative = flipped).
fn norm_rect(r: [f64; 4]) -> [i64; 4] {
    let (mut x, mut y, mut w, mut h) = (r[0], r[1], r[2], r[3]);
    if w < 0.0 {
        x += w;
        w = -w;
    }
    if h < 0.0 {
        y += h;
        h = -h;
    }
    [x.floor() as i64, y.floor() as i64, w.round() as i64, h.round() as i64]
}

/// u/v axes per face (same orientation rules as box UV)
fn axes(face: Face) -> ((usize, bool), (usize, bool)) {
    match face {
        Face::PosX => ((2, false), (1, false)),
        Face::NegZ => ((0, false), (1, false)),
        Face::NegX => ((2, true), (1, false)),
        Face::PosZ => ((0, true), (1, false)),
        Face::PosY => ((0, false), (2, false)),
        Face::NegY => ((0, false), (2, true)),
    }
}

fn face_map(c: &Cube, face: Face) -> Option<FaceMap> {
    if let Uv::PerFace(list) = &c.uv {
        // mirror swaps east/west and up/down for per-face UV (formats.md §2.2);
        let lookup = if c.mirror {
            match face {
                Face::PosX => Face::NegX,
                Face::NegX => Face::PosX,
                Face::PosY => Face::NegY,
                Face::NegY => Face::PosY,
                f => f,
            }
        } else {
            face
        };
        let f = list.iter().find(|x| x.face() == Some(lookup))?;
        let (u, v) = axes(face);
        // Map each geometry corner back to the clockwise-rotated texture.
        // corner_uvs mirrors U after the turn, then applies signed extents.
        let flip = |(axis, pos): (usize, bool)| (axis, !pos);
        let (u, v) = match f.rotation.rem_euclid(360) {
            90 => (v, flip(u)),
            180 => (flip(u), flip(v)),
            270 => (flip(v), u),
            _ => (u, v),
        };
        return Some(FaceMap { rect: [f.uv[0], f.uv[1], f.size[0], f.size[1]], u, v });
    }
    let Uv::Box([u, v]) = c.uv else { return None };
    let w = c.size[0].floor().max(0.0);
    let h = c.size[1].floor().max(0.0);
    let d = c.size[2].floor().max(0.0);
    let east = [u, v + d, d, h];
    let west = [u + d + w, v + d, d, h];
    // mirror: the east rect lands on the -x side and the west rect on +x
    let (pos_x, neg_x) = if c.mirror { (west, east) } else { (east, west) };
    Some(match face {
        Face::PosX => FaceMap { rect: pos_x, u: (2, false), v: (1, false) },
        Face::NegZ => FaceMap { rect: [u + d, v + d, w, h], u: (0, false), v: (1, false) },
        Face::NegX => FaceMap { rect: neg_x, u: (2, true), v: (1, false) },
        Face::PosZ => FaceMap { rect: [u + 2.0 * d + w, v + d, w, h], u: (0, true), v: (1, false) },
        Face::PosY => FaceMap { rect: [u + d, v, w, d], u: (0, false), v: (2, false) },
        Face::NegY => FaceMap { rect: [u + d + w, v, w, d], u: (0, false), v: (2, true) },
    })
}

/// Texture coordinates (in texels) of the 4 corners of a face, in the order given by `corners`
/// (corner index bits: 1 = max x, 2 = max y, 4 = max z, like `render::cube_corners`).
pub fn corner_uvs(c: &Cube, face: Face, corners: [usize; 4]) -> Option<[[f64; 2]; 4]> {
    let fm = face_map(c, face)?;
    let t = |k: usize, (axis, pos): (usize, bool), mirror: bool| {
        let mut t = ((k >> axis) & 1) as f64;
        if !pos {
            t = 1.0 - t;
        }
        if mirror {
            t = 1.0 - t;
        }
        t
    };
    Some(corners.map(|k| {
        [fm.rect[0] + t(k, fm.u, c.mirror) * fm.rect[2], fm.rect[1] + t(k, fm.v, false) * fm.rect[3]]
    }))
}

const PALETTE: [Rgb; 8] = [
    [120, 190, 205],
    [230, 220, 120],
    [235, 165, 95],
    [215, 110, 110],
    [130, 160, 215],
    [170, 135, 205],
    [130, 200, 130],
    [215, 150, 190],
];

/// Colour of one face: painted face > cube/bone colour > palette by bone index.
pub fn face_color(m: &Model, bone_index: usize, cube: &Cube, face: Face) -> Rgb {
    let b = &m.bones[bone_index];
    m.look
        .cube_paint
        .get(&(b.name.clone(), cube.name.clone()))
        .and_then(|p| p[face.index()])
        .or_else(|| m.look.bone_colors.get(&b.name).copied())
        .unwrap_or(PALETTE[bone_index % PALETTE.len()])
}

/// Whether a face is painted with `glow` (emissive).
pub fn is_glow(m: &Model, bone_index: usize, cube: &Cube, face: Face) -> bool {
    let b = &m.bones[bone_index];
    m.look.cube_glow.get(&(b.name.clone(), cube.name.clone())).is_some_and(|g| g[face.index()])
}

/// The emissive layer for GeckoLib's AutoGlowingGeoLayer: glowing faces in their colour, everything
/// else transparent. `None` when nothing glows.
pub fn glowmask(m: &Model) -> Option<Texture> {
    let full = generate(m);
    if full.emit.is_empty() {
        return None;
    }
    let mut g = Texture::new(full.w, full.h);
    for (i, e) in full.emit.iter().enumerate() {
        if *e > 0 {
            g.rgba[i * 4..i * 4 + 3].copy_from_slice(&full.rgba[i * 4..i * 4 + 3]);
            g.rgba[i * 4 + 3] = 255;
        }
    }
    Some(g)
}

/// Small deterministic hash for texel noise.
fn hash(x: i64, y: i64, salt: u64) -> f64 {
    let mut h = (x as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (y as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ salt;
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    (h % 10_000) as f64 / 10_000.0
}

/// Smooth value noise on a grid of `cell` pixels (bilinear between hashed corners), 0..1.
fn value_noise(x: i64, y: i64, cell: i64, salt: u64) -> f64 {
    let cell = cell.max(1);
    let (cx, cy) = (x.div_euclid(cell), y.div_euclid(cell));
    let (fx, fy) = (x.rem_euclid(cell) as f64 / cell as f64, y.rem_euclid(cell) as f64 / cell as f64);
    let s = |t: f64| t * t * (3.0 - 2.0 * t);
    let (sx, sy) = (s(fx), s(fy));
    let a = hash(cx, cy, salt) * (1.0 - sx) + hash(cx + 1, cy, salt) * sx;
    let b = hash(cx, cy + 1, salt) * (1.0 - sx) + hash(cx + 1, cy + 1, salt) * sx;
    a * (1.0 - sy) + b * sy
}

/// Brightness factor for a fur texel. Each pixel column is a run of strands of random length
/// along v: dark at the root, light at the tip, each strand with its own tone. On top of that,
/// soft clumps give the coat patches of lighter and darker fur. `d` = texels per UV unit.
fn fur_factor(fur: f64, x: i64, y: i64, d: i64) -> f64 {
    // short strands (1-2 UV units), each column starts at its own offset so the tips form
    // a broken, scale-like pattern instead of long continuous grain
    let len = (d + (hash(x, 0, 21) * d as f64) as i64).max(2);
    let off = (hash(x, 1, 23) * len as f64) as i64;
    let k = (y + off).rem_euclid(len);
    let seg = (y + off).div_euclid(len);
    let t = k as f64 / (len - 1) as f64; // 0 = root, 1 = tip
    let strand = hash(x, seg, 11) * 2.0 - 1.0;
    // two octaves of soft clumps: big patches and smaller tufts. They carry the shape; the
    // strands only add a quiet texture, otherwise the coat turns into grain at viewing distance.
    let clump = (value_noise(x, y, 6 * d, 31) * 0.65 + value_noise(x, y, 2 * d, 33) * 0.35) * 2.0 - 1.0;
    let crease = if hash(x, seg, 37) < 0.04 { -1.0 } else { 0.0 };
    1.0 + fur * (0.04 * strand + 0.12 * (t - 0.5) + 0.32 * clump + 0.10 * crease)
}

/// Rounds a brightness factor to steps of `step`, so a face uses a few clean tones (like
/// hand-made pixel art) instead of a different shade on every pixel.
fn posterize(f: f64, step: f64) -> f64 {
    // steps around 1.0, so an untouched colour stays exactly the colour from the .bf file
    if step <= 0.0 { f } else { 1.0 + ((f - 1.0) / step).round() * step }
}

/// Brightness step for texture tones: finer for high-resolution textures, but never per-pixel noise.
const TONE_STEP: f64 = 0.045;

#[cfg(test)]
mod tone_tests {
    use super::*;

    #[test]
    fn posterize_keeps_exact_colour_and_snaps_noise() {
        assert_eq!(posterize(1.0, TONE_STEP), 1.0);
        assert!((posterize(1.01, TONE_STEP) - 1.0).abs() < 1e-9);
        assert!((posterize(0.93, TONE_STEP) - 0.91).abs() < 1e-9);
    }
}

fn shade(c: Rgb, f: f64) -> [u8; 4] {
    let s = |v: u8| (v as f64 * f).round().clamp(0.0, 255.0) as u8;
    [s(c[0]), s(c[1]), s(c[2]), 255]
}

/// Like `shade`, but with pixel-art hue shifting: darker texels turn towards blue-violet
/// (hue 250°), lighter ones towards warm yellow (hue 50°), at most `max_deg` degrees.
/// Grey colours stay grey. `max_deg` = 0 is plain `shade`.
fn shade_hue(c: Rgb, f: f64, max_deg: f64) -> [u8; 4] {
    if max_deg <= 0.0 || (f - 1.0).abs() < 1e-6 {
        return shade(c, f);
    }
    let [r, g, b] = c.map(|v| v as f64 / 255.0);
    let (mx, mn) = (r.max(g).max(b), r.min(g).min(b));
    let delta = mx - mn;
    if delta < 0.04 {
        return shade(c, f);
    }
    let mut h = if mx == r {
        60.0 * (((g - b) / delta).rem_euclid(6.0))
    } else if mx == g {
        60.0 * ((b - r) / delta + 2.0)
    } else {
        60.0 * ((r - g) / delta + 4.0)
    };
    let s = delta / mx;
    let v = (mx * f).clamp(0.0, 1.0);
    let target = if f < 1.0 { 250.0 } else { 50.0 };
    let amount = ((f - 1.0).abs() * 60.0).min(max_deg);
    // move the hue along the shorter way round the colour wheel
    let mut diff = (target - h).rem_euclid(360.0);
    if diff > 180.0 {
        diff -= 360.0;
    }
    h = (h + diff.signum() * amount.min(diff.abs())).rem_euclid(360.0);
    // lights lose a little saturation, shadows gain a little (saturation peaks in the mid tones)
    let s = (s * if f > 1.0 { 1.0 - (f - 1.0) * 0.4 } else { 1.0 + (1.0 - f) * 0.25 }).clamp(0.0, 1.0);
    let c2 = v * s;
    let x = c2 * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let (r1, g1, b1) = match (h / 60.0) as u32 {
        0 => (c2, x, 0.0),
        1 => (x, c2, 0.0),
        2 => (0.0, c2, x),
        3 => (0.0, x, c2),
        4 => (x, 0.0, c2),
        _ => (c2, 0.0, x),
    };
    let m = v - c2;
    let to = |u: f64| ((u + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    [to(r1), to(g1), to(b1), 255]
}

/// Texture pixels per UV unit.
pub fn density(m: &Model) -> u32 {
    m.look.density.max(1)
}

/// Calls `f(x, y, tu, tv, border)` for every texture pixel of a face rect (in UV units),
/// with tu/tv = 0..1 across the rect and `border` for the outermost pixel ring.
fn each_pixel(rect: [f64; 4], d: u32, mut f: impl FnMut(i64, i64, f64, f64, bool)) {
    let [x0, y0, w, h] = norm_rect(rect);
    let d = d as i64;
    let (px0, py0, pw, ph) = (x0 * d, y0 * d, w * d, h * d);
    for y in py0..py0 + ph {
        for x in px0..px0 + pw {
            let tu = if pw > 1 { (x - px0) as f64 / (pw - 1) as f64 } else { 0.5 };
            let tv = if ph > 1 { (y - py0) as f64 / (ph - 1) as f64 } else { 0.5 };
            let border = x == px0 || y == py0 || x == px0 + pw - 1 || y == py0 + ph - 1;
            f(x, y, tu, tv, border);
        }
    }
}

/// Where on the model a texel sits: (across, along, height) in model pixels, for a point at
/// fraction (li, lj) of a face as seen from outside (li left→right, lj top→bottom).
/// Side faces: across = the horizontal world axis of that face, along = height (downwards = larger
/// texel row). Top/bottom: across = x, along = z, so back fur flows towards the tail.
/// Bone rotations are ignored; for fur and light this is close enough.
fn face_world(c: &Cube, face: Face, li: f64, lj: f64) -> (f64, f64, f64) {
    let ([x, y, z], [sx, sy, sz]) = (c.from, c.size);
    let h = y + sy * (1.0 - lj);
    match face {
        // seen from outside, "right" on +x points to -z, on -x to +z, on the front to -x, on the back to +x
        Face::PosX => (z + sz * (1.0 - li), h, h),
        Face::NegX => (z + sz * li, h, h),
        Face::NegZ => (x + sx * (1.0 - li), h, h),
        Face::PosZ => (x + sx * li, h, h),
        Face::PosY => (x + sx * li, z + sz * lj, y + sy),
        Face::NegY => (x + sx * li, z + sz * lj, y),
    }
}

/// Texel grid position for fur and noise, taken from the model instead of the texture sheet, so
/// the coat runs on across neighbouring parts instead of starting fresh on every cube.
fn fur_cell(face: Face, across: f64, along: f64, d: i64) -> (i64, i64) {
    let df = d as f64;
    match face {
        // strands hang down: texel rows grow downwards, world height grows upwards
        Face::PosY | Face::NegY => ((across * df).floor() as i64 + 100_000, (along * df).floor() as i64),
        _ => ((across * df).floor() as i64, (-along * df).floor() as i64),
    }
}

/// Paints the box-UV texture from the colours in the model.
pub fn generate(m: &Model) -> Texture {
    let d = density(m);
    let mut t = Texture::new(m.tex_w * d, m.tex_h * d);
    // height range of the whole model: light falls off from top to bottom across all parts
    // together, so stacked parts continue each other instead of each having its own gradient
    let (ymin, ymax) = m.bones.iter().flat_map(|b| &b.cubes).fold((f64::MAX, f64::MIN), |(lo, hi), c| {
        (lo.min(c.from[1]), hi.max(c.from[1] + c.size[1]))
    });
    let yspan = (ymax - ymin).max(1.0);
    // Mirrored cubes share the box UV of their source. The first cube that owns a UV spot paints
    // it; later cubes with the same spot and size (the mirror copies) must not paint over it.
    let mut painted: Vec<([u64; 2], [u64; 3])> = Vec::new();
    for (bi, b) in m.bones.iter().enumerate() {
        for c in &b.cubes {
            if let Uv::Box([u, v]) = c.uv {
                let key = ([u.to_bits(), v.to_bits()], c.size.map(|s| s.floor().to_bits()));
                if painted.contains(&key) {
                    continue;
                }
                painted.push(key);
            }
            for face in Face::ALL {
                let Some(fm) = face_map(c, face) else { continue };
                let col = face_color(m, bi, c, face);
                let glow = is_glow(m, bi, c, face);
                // light from above: side faces fade from light (top) to dark (bottom)
                let base = match face {
                    // Minecraft already lights top faces brighter; baking in more makes thin tops glow like lines
                    Face::PosY => 1.0 + m.look.shade * 0.12,
                    Face::NegY => 1.0 - m.look.shade * 0.5,
                    _ => 1.0,
                };
                let side = !matches!(face, Face::PosY | Face::NegY);
                let dd = d as i64;
                let [rx0, ry0, rw, rh] = norm_rect(fm.rect);
                let (fpx0, fpy0, fpw, fph) = (rx0 * dd, ry0 * dd, (rw * dd).max(1), (rh * dd).max(1));
                each_pixel(fm.rect, d, |x, y, _tu, tv, border| {
                    let li = ((x - fpx0) as f64 + 0.5) / fpw as f64;
                    let lj = ((y - fpy0) as f64 + 0.5) / fph as f64;
                    let (across, along, height) = face_world(c, face, li, lj);
                    let (wx, wy) = fur_cell(face, across, along, dd);
                    let mut f = base * (1.0 + m.look.noise * (hash(wx, wy, 7) * 2.0 - 1.0) * 0.5);
                    if m.look.fur > 0.0 && !glow {
                        f *= fur_factor(m.look.fur, wx, wy, dd);
                    }
                    if side && !glow {
                        // mostly one gradient over the whole animal, plus a little form shading per part
                        let hn = (height - ymin) / yspan;
                        f *= 1.0 + m.look.shade * (0.9 * (hn - 0.5) + 0.25 * (0.5 - tv));
                    }
                    if border && !glow {
                        // side faces: the top rim catches light, the bottom rim sits in shadow
                        f *= if side && tv <= 0.0 {
                            1.0 + m.look.edge * 0.08
                        } else if side && tv >= 1.0 {
                            1.0 - m.look.edge * 0.6
                        } else {
                            1.0 - m.look.edge * 0.35
                        };
                    }
                    t.set(x, y, if glow { shade(col, f) } else { shade_hue(col, posterize(f, TONE_STEP), m.look.hue) });
                    if glow {
                        t.set_emit(x, y);
                    }
                });
            }
            // details painted onto faces
            for mk in m.look.marks.iter().filter(|mk| mk.bone == b.name && mk.cube == c.name) {
                let Some(fm) = face_map(c, mk.face) else { continue };
                let [x0, y0, w, h] = norm_rect(fm.rect);
                // u runs left to right as seen from outside; mirrored cubes read the rect backwards
                let u = if c.mirror { w as f64 - mk.rect[0] - mk.rect[2] } else { mk.rect[0] };
                let dd = d as f64;
                let (px0, py0) = (((x0 as f64 + u) * dd).round() as i64, ((y0 as f64 + mk.rect[1]) * dd).round() as i64);
                let (pw, ph) = ((mk.rect[2] * dd).round() as i64, (mk.rect[3] * dd).round() as i64);
                // a mark never leaves its face: box UV rounds sizes down, so a mark sized to the
                // cube would otherwise spill onto the neighbouring face in the texture
                let di = d as i64;
                let (fx0, fy0) = (x0 as i64 * di, y0 as i64 * di);
                let (fx1, fy1) = (fx0 + w as i64 * di, fy0 + h as i64 * di);
                let side = !matches!(mk.face, Face::PosY | Face::NegY);
                let (fw, fh) = ((fx1 - fx0).max(1), (fy1 - fy0).max(1));
                for y in py0.max(fy0)..(py0 + ph).min(fy1) {
                    for x in px0.max(fx0)..(px0 + pw).min(fx1) {
                        let li = ((x - fx0) as f64 + 0.5) / fw as f64;
                        let lj = ((y - fy0) as f64 + 0.5) / fh as f64;
                        let (across, along, height) = face_world(c, mk.face, li, lj);
                        let (wx, wy) = fur_cell(mk.face, across, along, di);
                        let mut f = if mk.glow { 1.0 } else { 1.0 + m.look.noise * (hash(wx, wy, 13) * 2.0 - 1.0) * 0.3 };
                        // larger fur patches (belly, back stripe) keep the strand look and the light of
                        // the coat around them, so they blend in; small details stay crisp
                        if !mk.glow && m.look.fur > 0.0 && pw.min(ph) >= 2 * d as i64 {
                            f *= fur_factor(m.look.fur * 0.7, wx, wy, di);
                            if side {
                                let hn = (height - ymin) / yspan;
                                f *= 1.0 + m.look.shade * (0.9 * (hn - 0.5) + 0.25 * (0.5 - lj));
                            }
                        }
                        t.set(x, y, if mk.glow { shade(mk.color, f) } else { shade_hue(mk.color, posterize(f, TONE_STEP), m.look.hue) });
                        if mk.glow {
                            t.set_emit(x, y);
                        }
                    }
                }
            }
        }
    }
    t
}

/// 3x5 pixel letters for the test pattern: R(echts) L(inks) O(ben) U(nten) V(orne) H(inten).
fn glyph(face: Face) -> [u8; 5] {
    match face {
        Face::PosX => [0b110, 0b101, 0b110, 0b101, 0b101], // R
        Face::NegX => [0b100, 0b100, 0b100, 0b100, 0b111], // L
        Face::PosY => [0b111, 0b101, 0b101, 0b101, 0b111], // O
        Face::NegY => [0b101, 0b101, 0b101, 0b101, 0b111], // U
        Face::NegZ => [0b101, 0b101, 0b101, 0b101, 0b010], // V
        Face::PosZ => [0b101, 0b101, 0b111, 0b101, 0b101], // H
    }
}

/// Test pattern: every face gets its own colour and its letter (R L O U V H) upright in the
/// texture. If a letter appears mirrored or upside down on the model, the UV orientation is wrong.
pub fn debug(m: &Model) -> Texture {
    let colors: [(Face, Rgb); 6] = [
        (Face::PosX, [220, 80, 80]),
        (Face::NegX, [80, 170, 90]),
        (Face::PosY, [235, 235, 235]),
        (Face::NegY, [165, 165, 165]), // light enough that the dark "U" stays readable
        (Face::NegZ, [80, 120, 220]),
        (Face::PosZ, [230, 190, 70]),
    ];
    let mut t = Texture::new(m.tex_w, m.tex_h);
    let mut painted: Vec<([u64; 2], [u64; 3])> = Vec::new();
    for b in &m.bones {
        for c in &b.cubes {
            // same rule as `generate`: a mirrored copy shares its source's spot and must not repaint it
            if let Uv::Box([u, v]) = c.uv {
                let key = ([u.to_bits(), v.to_bits()], c.size.map(|s| s.floor().to_bits()));
                if painted.contains(&key) {
                    continue;
                }
                painted.push(key);
            }
            for (face, col) in colors {
                let Some(fm) = face_map(c, face) else { continue };
                let [x0, y0, w, h] = norm_rect(fm.rect);
                for y in y0..y0 + h {
                    for x in x0..x0 + w {
                        t.set(x, y, [col[0], col[1], col[2], 255]);
                    }
                }
                // letter is laid out for the unmirrored cube; mirrored cubes show it mirrored on purpose
                if w >= 3 && h >= 5 {
                    let (gx, gy) = (x0 + (w - 3) / 2, y0 + (h - 5) / 2);
                    for (row, bits) in glyph(face).iter().enumerate() {
                        for col_i in 0..3 {
                            if bits & (0b100 >> col_i) != 0 {
                                t.set(gx + col_i, gy + row as i64, [20, 20, 20, 255]);
                            }
                        }
                    }
                }
            }
        }
    }
    t
}

/// The texture the previews should use: the PNG from `texture … file …` (relative to `base_dir`)
/// or a generated one.
pub fn for_model(m: &Model, base_dir: &Path) -> anyhow::Result<Texture> {
    match &m.look.file {
        Some(f) => {
            let t = Texture::load_png(&base_dir.join(f))?;
            let k = t.w / m.tex_w.max(1);
            if k == 0 || t.w != m.tex_w * k || t.h != m.tex_h * k {
                anyhow::bail!(
                    "Textur {f} ist {}x{}, im Modell steht texture {}x{} (erlaubt sind ganze Vielfache)",
                    t.w,
                    t.h,
                    m.tex_w,
                    m.tex_h
                );
            }
            Ok(t)
        }
        None => Ok(generate(m)),
    }
}

pub fn encode_png(t: &Texture) -> anyhow::Result<Vec<u8>> {
    let mut buf = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut buf, t.w, t.h);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header()?.write_image_data(&t.rgba)?;
    }
    Ok(buf)
}

pub fn to_base64(bytes: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for ch in bytes.chunks(3) {
        let n = (ch[0] as u32) << 16 | (*ch.get(1).unwrap_or(&0) as u32) << 8 | *ch.get(2).unwrap_or(&0) as u32;
        s.push(T[(n >> 18) as usize & 63] as char);
        s.push(T[(n >> 12) as usize & 63] as char);
        s.push(if ch.len() > 1 { T[(n >> 6) as usize & 63] as char } else { '=' });
        s.push(if ch.len() > 2 { T[n as usize & 63] as char } else { '=' });
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cube_model(extra: &str) -> Model {
        crate::compile(&format!("texture 64x64\nbone b\ncube c size 8 12 4 at 0 0 0 uv 0 0\n{extra}")).unwrap()
    }

    #[test]
    fn faces_land_in_box_uv_rects() {
        let m = cube_model("paint b.c +x #ff0000\npaint b.c front #00ff00\npaint b.c top #0000ff");
        let t = generate(&m);
        // w=8 h=12 d=4: east (= +x) at (0,4) 4x12, north (front) at (4,4) 8x12, up at (4,0) 8x4
        assert_eq!(&t.get(1, 6)[..3], &[255, 0, 0]);
        assert_eq!(&t.get(6, 6)[..3], &[0, 255, 0]);
        assert_eq!(&t.get(6, 1)[..3], &[0, 0, 255]);
        // unused corner stays transparent
        assert_eq!(t.get(1, 1)[3], 0);
        // nothing outside the footprint 24x16
        assert_eq!(t.get(30, 5)[3], 0);
    }

    #[test]
    fn front_face_corners_follow_outside_view() {
        let m = cube_model("");
        let c = &m.bones[0].cubes[0];
        // front (-z) corners 0 (min x, min y) and 1 (max x, min y): seen from the front,
        // +x is on the left, so the min-x corner is at the right end of the rect (u = 4 + 8)
        let uv = corner_uvs(c, Face::NegZ, [0, 1, 3, 2]).unwrap();
        assert_eq!(uv[0], [12.0, 16.0]); // min x, bottom
        assert_eq!(uv[1], [4.0, 16.0]); // max x, bottom
        assert_eq!(uv[2], [4.0, 4.0]); // max x, top
    }

    #[test]
    fn per_face_rotation_matches_geckolib_corner_order() {
        // VertexSet quad order (docs/formats.md §2.2–3), not the renderer's winding.
        let quads = [
            ("north", Face::NegZ, [2, 3, 1, 0]),
            ("south", Face::PosZ, [7, 6, 4, 5]),
            ("east", Face::PosX, [3, 7, 5, 1]),
            ("west", Face::NegX, [6, 2, 0, 4]),
            ("up", Face::PosY, [6, 7, 3, 2]),
            ("down", Face::NegY, [0, 1, 5, 4]),
        ];
        for (i, (name, _, _)) in quads.iter().enumerate() {
            for mirror in [false, true] {
                let target = if mirror { [0, 1, 3, 2, 5, 4][i] } else { i };
                let (_, face, corners) = quads[target];
                for (degrees, turns) in [(0, 0), (90, 1), (180, 2), (270, 3), (-90, 3), (450, 1)] {
                    let flag = if mirror { "mirror" } else { "" };
                    let m = crate::compile(&format!(
                        "texture 64x64\nbone b\ncube c size 8 12 4 at 0 0 0 face {name} 16 13 -6 4 rot {degrees} {flag}"
                    )).unwrap();
                    let c = &m.bones[0].cubes[0];
                    // Signed, non-square UV rectangle; GeckoLib reverses U unless mirrored.
                    let (a, b) = if mirror { (16.0, 10.0) } else { (10.0, 16.0) };
                    let mut expected = [[a, 13.0], [b, 13.0], [b, 17.0], [a, 17.0]];
                    expected.rotate_left(turns);
                    assert_eq!(corner_uvs(c, face, corners), Some(expected), "{name} {degrees} {flag}");
                }
            }
        }
    }

    #[test]
    fn rotated_north_reaches_native_pixels_and_web_data() {
        use crate::render::{render_view, Pose, View};
        let m = crate::compile(
            "texture 2x2\nbone b\ncube c size 2 2 1 at 0 0 0 face north 0 0 2 2 rot 90",
        ).unwrap();
        // Red/green on top, blue/yellow below. Emit mask removes lighting.
        let tex = Texture {
            w: 2, h: 2,
            rgba: vec![255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255],
            emit: vec![1; 4],
        };
        let img = render_view(&m, &Pose::new(), View::Front, 64, None, Some(&tex));
        for (x, y, expected) in [
            (16, 16, [0, 0, 255]), (48, 16, [255, 0, 0]),
            (16, 48, [255, 255, 0]), (48, 48, [0, 255, 0]),
        ] {
            let i: usize = (y * 64 + x) * 3;
            assert_eq!(&img.rgb[i..i + 3], &expected);
        }
        let data = crate::web::data_json(&m, &[], Some(&tex));
        assert_eq!(
            data["bones"][0]["cubes"][0]["uv"][4],
            serde_json::json!([[2.0, 0.0], [2.0, 2.0], [0.0, 2.0], [0.0, 0.0]]),
        );
    }

    #[test]
    fn mirrored_cube_uses_the_other_side_rect_reversed() {
        let m = crate::compile("texture 64x64\nbone r\ncube c size 4 4 4 at 6 0 0 uv 0 0\nmirror r -> l").unwrap();
        let r = &m.bones[0].cubes[0];
        let l = &m.bones[1].cubes[0];
        // the right cube's +x face and the mirrored cube's -x face use the same east rect
        let a = corner_uvs(r, Face::PosX, [1, 3, 7, 5]).unwrap();
        let b = corner_uvs(l, Face::NegX, [0, 2, 6, 4]).unwrap();
        assert_eq!(a, b);
    }

    #[test]
    fn mirror_copy_does_not_paint_over_the_source() {
        let m = crate::compile("texture 64x64\nbone r\ncube c size 4 4 4 at 6 0 0\npaint r #ff0000\nmirror r -> l\npaint l #00ff00")
            .unwrap();
        let t = generate(&m);
        let Uv::Box([u, v]) = m.bones[0].cubes[0].uv else { panic!() };
        // front rect of the shared spot keeps the source colour
        assert_eq!(&t.get(u as i64 + 5, v as i64 + 5)[..3], &[255, 0, 0]);
    }

    #[test]
    fn style_noise_varies_but_stays_close() {
        let m = cube_model("paint b.c all #808080\nstyle noise 0.2 edge 0");
        let t = generate(&m);
        let vals: Vec<u8> = (5..11).map(|x| t.get(x, 8)[0]).collect();
        assert!(vals.iter().any(|v| *v != vals[0]), "{vals:?}");
        assert!(vals.iter().all(|v| (*v as i32 - 128).abs() <= 14), "{vals:?}");
    }

    #[test]
    fn png_round_trip() {
        let m = cube_model("paint b.c all #123456");
        let t = generate(&m);
        let dir = std::env::temp_dir().join(format!("bf_tex_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.png");
        t.write_png(&p).unwrap();
        assert_eq!(Texture::load_png(&p).unwrap(), t);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn glowmask_only_has_glowing_faces() {
        let m = cube_model("paint b.c #102030
paint b.c front #00ff00 glow");
        let g = glowmask(&m).unwrap();
        assert_eq!(g.get(6, 6), [0, 255, 0, 255]); // front rect
        assert_eq!(g.get(1, 6)[3], 0); // +x rect stays transparent
        assert!(glowmask(&cube_model("")).is_none());
    }

    #[test]
    fn density_doubles_pixels_and_shade_darkens_bottom() {
        let m = cube_model("paint b.c all #808080
style noise 0 edge 0 shade 0.4 density 2");
        let t = generate(&m);
        assert_eq!((t.w, t.h), (128, 128));
        // front rect (UV 4,4 8x12) -> pixels 8..24 x 8..32: top lighter than bottom
        let top = t.get(12, 8)[0];
        let bottom = t.get(12, 31)[0];
        assert!(top > bottom + 20, "{top} {bottom}");
    }

    #[test]
    fn marks_paint_details_and_glow() {
        // skull 8x8x8 at uv 0,0: front rect starts at (8, 8)
        let m = crate::compile("texture 64x64
bone h
cube s size 8 8 8 at 0 0 0 uv 0 0
paint h #804020
mark h.s front 1 2 2 1 #00ff00 glow").unwrap();
        let t = generate(&m);
        assert_eq!(&t.get(9, 10)[..3], &[0, 255, 0]);
        assert_eq!(&t.get(10, 10)[..3], &[0, 255, 0]);
        assert_ne!(&t.get(11, 10)[..3], &[0, 255, 0]);
        let g = glowmask(&m).unwrap();
        assert_eq!(g.get(9, 10)[3], 255);
        assert_eq!(g.get(12, 12)[3], 0);
        assert!(crate::compile("bone h
cube s size 2 2 2 at 0 0 0
mark h.s front 1 1 2 2 #ffffff").is_err());
    }

    #[test]
    fn mark_sized_to_fractional_cube_stays_on_its_face() {
        // depth 4.5 is 4 px wide in box UV; a mark over the full 4.5 must not reach the front face
        let m = crate::compile("texture 64x64
bone h
cube s size 8 8 4.5 at 0 0 0 uv 0 0
paint h #804020
mark h.s +x 0 0 4.5 8 #00ff00 glow
mark h.s -x 0 0 4.5 8 #00ff00 glow").unwrap();
        let t = generate(&m);
        let front = face_map(&m.bones[0].cubes[0], Face::NegZ).unwrap();
        let [x0, y0, w, h] = norm_rect(front.rect);
        for y in y0 as i64..(y0 + h) as i64 {
            for x in x0 as i64..(x0 + w) as i64 {
                assert_ne!(&t.get(x, y)[..3], &[0, 255, 0], "mark spilled onto the front face at {x},{y}");
            }
        }
    }

    #[test]
    fn hue_shift_cools_shadows_and_warms_lights() {
        let orange = [212, 105, 31];
        let dark = shade_hue(orange, 0.7, 15.0);
        let plain = shade(orange, 0.7);
        // orange shadows turn towards red-violet: less green relative to red
        let ratio = |c: [u8; 4]| c[1] as f64 / c[0] as f64;
        assert!(ratio(dark) < ratio(plain), "Schatten sollen kühler/röter werden: {dark:?} vs {plain:?}");
        let light = shade_hue(orange, 1.2, 15.0);
        assert!(light[1] > shade(orange, 1.2)[1], "Lichter sollen Richtung Gelb gehen");
        assert_eq!(shade_hue([128, 128, 128], 0.7, 15.0), shade([128, 128, 128], 0.7), "Grau bleibt grau");
    }

    #[test]
    fn base64() {
        assert_eq!(to_base64(b"Man"), "TWFu");
        assert_eq!(to_base64(b"Ma"), "TWE=");
        assert_eq!(to_base64(b"M"), "TQ==");
    }
}
