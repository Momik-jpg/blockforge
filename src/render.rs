//! Software renderer for preview images, so models and poses can be checked without Blockbench.
//! Orthographic, z-buffered, one flat colour per bone, face shading and outlines.
//! Works in editor space; bone and cube rotations follow GeckoLib (X, then Y, then Z, around the pivot).

use std::collections::HashMap;

use crate::model::{Face, Model, Vec3};
use crate::texture::{self, Texture};

/// Animated offset of one bone in editor space, like GeckoLib applies it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BonePose {
    /// Degrees, added to the rest rotation.
    pub rot: Vec3,
    /// Pixels, moves the bone before pivot and rotation.
    pub pos: Vec3,
    /// Factor around the pivot.
    pub scale: Vec3,
}

impl Default for BonePose {
    fn default() -> Self {
        BonePose { rot: [0.0; 3], pos: [0.0; 3], scale: [1.0; 3] }
    }
}

impl BonePose {
    pub fn rot(r: Vec3) -> Self {
        BonePose { rot: r, ..Default::default() }
    }
}

pub type Pose = HashMap<String, BonePose>;

pub type Mat = [[f64; 4]; 4];

pub fn ident() -> Mat {
    let mut m = [[0.0; 4]; 4];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    m
}

pub fn mul(a: &Mat, b: &Mat) -> Mat {
    let mut r = [[0.0; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            r[i][j] = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    r
}

pub fn translate(t: Vec3) -> Mat {
    let mut m = ident();
    m[0][3] = t[0];
    m[1][3] = t[1];
    m[2][3] = t[2];
    m
}

/// Rz * Ry * Rx: a vertex is rotated about X first, then Y, then Z (formats.md §1.4).
pub fn rotate_zyx(deg: Vec3) -> Mat {
    let (x, y, z) = (deg[0].to_radians(), deg[1].to_radians(), deg[2].to_radians());
    let (sx, cx, sy, cy, sz, cz) = (x.sin(), x.cos(), y.sin(), y.cos(), z.sin(), z.cos());
    let rx = [[1.0, 0.0, 0.0, 0.0], [0.0, cx, -sx, 0.0], [0.0, sx, cx, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let ry = [[cy, 0.0, sy, 0.0], [0.0, 1.0, 0.0, 0.0], [-sy, 0.0, cy, 0.0], [0.0, 0.0, 0.0, 1.0]];
    let rz = [[cz, -sz, 0.0, 0.0], [sz, cz, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0], [0.0, 0.0, 0.0, 1.0]];
    mul(&rz, &mul(&ry, &rx))
}

pub fn around(pivot: Vec3, rot: Vec3) -> Mat {
    mul(&translate(pivot), &mul(&rotate_zyx(rot), &translate([-pivot[0], -pivot[1], -pivot[2]])))
}

pub fn apply(m: &Mat, p: Vec3) -> Vec3 {
    [
        m[0][0] * p[0] + m[0][1] * p[1] + m[0][2] * p[2] + m[0][3],
        m[1][0] * p[0] + m[1][1] * p[1] + m[1][2] * p[2] + m[1][3],
        m[2][0] * p[0] + m[2][1] * p[1] + m[2][2] * p[2] + m[2][3],
    ]
}

/// World transform of every bone (same order as `m.bones`), parents applied first.
pub fn bone_matrices(m: &Model, pose: &Pose) -> Vec<Mat> {
    let mut out: Vec<Option<Mat>> = vec![None; m.bones.len()];
    fn resolve(m: &Model, pose: &Pose, i: usize, out: &mut Vec<Option<Mat>>, depth: usize) -> Mat {
        if let Some(x) = out[i] {
            return x;
        }
        let b = &m.bones[i];
        let parent = match (&b.parent, depth < m.bones.len()) {
            (Some(p), true) => match m.bone_index(p) {
                Some(pi) => resolve(m, pose, pi, out, depth + 1),
                None => ident(),
            },
            _ => ident(),
        };
        let p = pose.get(&b.name).copied().unwrap_or_default();
        let rot = [b.rotation[0] + p.rot[0], b.rotation[1] + p.rot[1], b.rotation[2] + p.rot[2]];
        // translate(pos) · T(pivot) · R · S · T(-pivot)   (formats.md §1.4)
        let mut scale = ident();
        for i in 0..3 {
            scale[i][i] = p.scale[i];
        }
        let local = mul(
            &translate(p.pos),
            &mul(
                &translate(b.pivot),
                &mul(&rotate_zyx(rot), &mul(&scale, &translate([-b.pivot[0], -b.pivot[1], -b.pivot[2]]))),
            ),
        );
        let world = mul(&parent, &local);
        out[i] = Some(world);
        world
    }
    (0..m.bones.len()).map(|i| resolve(m, pose, i, &mut out, 0)).collect()
}

/// The 8 world-space corners of a cube (inflate included).
pub fn cube_corners(m: &Model, mats: &[Mat], bone: usize, cube: usize) -> [Vec3; 8] {
    let c = &m.bones[bone].cubes[cube];
    let lo = [c.from[0] - c.inflate, c.from[1] - c.inflate, c.from[2] - c.inflate];
    let to = c.to();
    let hi = [to[0] + c.inflate, to[1] + c.inflate, to[2] + c.inflate];
    let local = if c.is_rotated() {
        let center = [
            c.from[0] + c.size[0] / 2.0,
            c.from[1] + c.size[1] / 2.0,
            c.from[2] + c.size[2] / 2.0,
        ];
        around(c.pivot.unwrap_or(center), c.rotation)
    } else {
        ident()
    };
    let full = mul(&mats[bone], &local);
    let mut out = [[0.0; 3]; 8];
    for (i, p) in out.iter_mut().enumerate() {
        let corner = [
            if i & 1 == 0 { lo[0] } else { hi[0] },
            if i & 2 == 0 { lo[1] } else { hi[1] },
            if i & 4 == 0 { lo[2] } else { hi[2] },
        ];
        *p = apply(&full, corner);
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    /// Looking at the front (-z side); the mob's right side (+x) is on the image's left.
    Front,
    /// From the mob's right (+x).
    Side,
    /// From above, front at the bottom.
    Top,
    /// Three-quarter view from front-right-above.
    Iso,
}

impl View {
    /// (forward, up hint) of the camera in editor space.
    fn axes(self) -> (Vec3, Vec3) {
        match self {
            View::Front => ([0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
            View::Side => ([-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            View::Top => ([0.0, -1.0, 0.0], [0.0, 0.0, 1.0]),
            View::Iso => ([-1.0, -0.8, 1.0], [0.0, 1.0, 0.0]),
        }
    }

    pub fn parse(s: &str) -> Option<View> {
        Some(match s {
            "front" => View::Front,
            "side" => View::Side,
            "top" => View::Top,
            "iso" => View::Iso,
            _ => return None,
        })
    }
}

fn norm(v: Vec3) -> Vec3 {
    let l = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    [v[0] / l, v[1] / l, v[2] / l]
}

fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// Faces of a cube as corner indices (see bit layout in `cube_corners`), wound consistently.
pub const FACES: [(Face, [usize; 4]); 6] = [
    (Face::NegX, [0, 2, 6, 4]),
    (Face::PosX, [1, 5, 7, 3]),
    (Face::NegY, [0, 4, 5, 1]),
    (Face::PosY, [2, 3, 7, 6]),
    (Face::NegZ, [0, 1, 3, 2]),
    (Face::PosZ, [4, 6, 7, 5]),
];

/// Pastel colours similar to Blockbench's marker colours.
const PALETTE: [[u8; 3]; 8] = [
    [120, 190, 205],
    [230, 220, 120],
    [235, 165, 95],
    [215, 110, 110],
    [130, 160, 215],
    [170, 135, 205],
    [130, 200, 130],
    [215, 150, 190],
];

#[derive(Clone, Debug)]
pub struct Image {
    pub w: u32,
    pub h: u32,
    pub rgb: Vec<u8>,
    /// Bone index + 1 per pixel, 0 = background. Used by tests.
    pub bone: Vec<u16>,
    /// Coverage per pixel when the background is transparent (RGBA output).
    pub alpha: Option<Vec<u8>>,
}

struct Tri {
    p: [Vec3; 3], // screen x, screen y, depth
    color: [u8; 3],
    shade: f64,
    /// texel coordinates per vertex, when a texture is used
    uv: Option<[[f64; 2]; 3]>,
    id: u32,
    bone: u16,
}

/// Renders one view into a square image of `size` pixels. `scale` = pixels per model pixel;
/// `None` fits the model into the image. With `tex`, faces show the texture (transparent texels
/// are holes, like cutout in Minecraft); without, every bone gets a flat colour.
pub fn render_view(m: &Model, pose: &Pose, view: View, size: u32, scale: Option<f64>, tex: Option<&Texture>) -> Image {
    render_view_at(m, pose, view, size, scale, None, tex)
}

/// Screen axes (right, up, forward) of a view.
fn camera(view: View) -> (Vec3, Vec3, Vec3) {
    let (f, up_hint) = view.axes();
    let f = norm(f);
    let r = norm(cross(f, up_hint));
    (r, cross(r, f), f)
}

/// Like `render_view`, but `center` (in screen units of the view) pins the image centre, so
/// several images can share one camera: animation frames, before/after, close-ups.
pub fn render_view_at(
    m: &Model,
    pose: &Pose,
    view: View,
    size: u32,
    scale: Option<f64>,
    center: Option<[f64; 2]>,
    tex: Option<&Texture>,
) -> Image {
    let mats = bone_matrices(m, pose);
    let (r, u, f) = camera(view);
    let light = norm([0.35, 1.0, -0.6]);

    let mut tris = Vec::new();
    let (mut min, mut max) = ([f64::MAX; 2], [f64::MIN; 2]);
    let mut id = 0u32;
    for (bi, b) in m.bones.iter().enumerate() {
        let color = PALETTE[bi % PALETTE.len()];
        for ci in 0..b.cubes.len() {
            let corners = cube_corners(m, &mats, bi, ci);
            for (face_kind, face) in FACES {
                id += 1;
                let uvs = tex.and_then(|_| texture::corner_uvs(&b.cubes[ci], face_kind, face));
                let w: Vec<Vec3> = face.iter().map(|&k| corners[k]).collect();
                let n = cross(
                    [w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]],
                    [w[3][0] - w[0][0], w[3][1] - w[0][1], w[3][2] - w[0][2]],
                );
                let nl = dot(n, n).sqrt();
                let glow = texture::is_glow(m, bi, &b.cubes[ci], face_kind);
                let shade = if glow {
                    1.0
                } else if nl > 0.0 {
                    0.62 + 0.38 * dot(norm(n), light).abs()
                } else {
                    0.8
                };
                let c = [
                    (color[0] as f64 * shade) as u8,
                    (color[1] as f64 * shade) as u8,
                    (color[2] as f64 * shade) as u8,
                ];
                let s: Vec<Vec3> = w.iter().map(|p| [dot(*p, r), dot(*p, u), dot(*p, f)]).collect();
                for p in &s {
                    min = [min[0].min(p[0]), min[1].min(p[1])];
                    max = [max[0].max(p[0]), max[1].max(p[1])];
                }
                for t in [[0, 1, 2], [0, 2, 3]] {
                    tris.push(Tri {
                        p: [s[t[0]], s[t[1]], s[t[2]]],
                        color: c,
                        shade,
                        uv: uvs.map(|u| [u[t[0]], u[t[1]], u[t[2]]]),
                        id,
                        bone: bi as u16 + 1,
                    });
                }
            }
        }
    }

    let n = (size * size) as usize;
    let mut img = Image { w: size, h: size, rgb: vec![0; n * 3], bone: vec![0; n], alpha: None };
    let bg = [36u8, 39, 46];
    for px in img.rgb.chunks_mut(3) {
        px.copy_from_slice(&bg);
    }
    if tris.is_empty() {
        return img;
    }
    let margin = size as f64 * 0.08;
    let scale = scale.unwrap_or_else(|| {
        let span = (max[0] - min[0]).max(max[1] - min[1]).max(1e-6);
        (size as f64 - 2.0 * margin) / span
    });
    let [cx, cy] = center.unwrap_or([(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0]);
    let to_px = |p: Vec3| -> Vec3 {
        [
            size as f64 / 2.0 + (p[0] - cx) * scale,
            size as f64 / 2.0 - (p[1] - cy) * scale,
            p[2],
        ]
    };

    let mut depth = vec![f64::MAX; n];
    let mut face = vec![0u32; n];
    for t in &tris {
        let [a, b, c] = [to_px(t.p[0]), to_px(t.p[1]), to_px(t.p[2])];
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-9 {
            continue;
        }
        let x0 = a[0].min(b[0]).min(c[0]).floor().max(0.0) as i64;
        let x1 = a[0].max(b[0]).max(c[0]).ceil().min(size as f64 - 1.0) as i64;
        let y0 = a[1].min(b[1]).min(c[1]).floor().max(0.0) as i64;
        let y1 = a[1].max(b[1]).max(c[1]).ceil().min(size as f64 - 1.0) as i64;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (px, py) = (x as f64 + 0.5, y as f64 + 0.5);
                let w0 = ((b[0] - px) * (c[1] - py) - (b[1] - py) * (c[0] - px)) / area;
                let w1 = ((c[0] - px) * (a[1] - py) - (c[1] - py) * (a[0] - px)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-9 || w1 < -1e-9 || w2 < -1e-9 {
                    continue;
                }
                let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                let i = (y as u32 * size + x as u32) as usize;
                if z >= depth[i] - 1e-6 {
                    continue;
                }
                let color = match (tex, t.uv) {
                    (Some(tx), Some(uv)) => {
                        let u = w0 * uv[0][0] + w1 * uv[1][0] + w2 * uv[2][0];
                        let v = w0 * uv[0][1] + w1 * uv[1][1] + w2 * uv[2][1];
                        // texture may be finer than the UV space (density > 1)
                        let (sx, sy) = (tx.w as f64 / m.tex_w.max(1) as f64, tx.h as f64 / m.tex_h.max(1) as f64);
                        let texel = tx.get((u * sx).floor() as i64, (v * sy).floor() as i64);
                        if texel[3] < 128 {
                            continue; // transparent texel: a hole, like cutout rendering
                        }
                        let (tx_x, tx_y) = ((u * sx).floor() as i64, (v * sy).floor() as i64);
                        let sh = if tx.glows(tx_x, tx_y) { 1.0 } else { t.shade };
                        [0, 1, 2].map(|k| (texel[k] as f64 * sh) as u8)
                    }
                    _ => t.color,
                };
                depth[i] = z;
                face[i] = t.id;
                img.bone[i] = t.bone;
                img.rgb[i * 3..i * 3 + 3].copy_from_slice(&color);
            }
        }
    }

    // outlines where the visible face changes
    let snapshot = face.clone();
    for y in 0..size {
        for x in 0..size {
            let i = (y * size + x) as usize;
            if snapshot[i] == 0 {
                continue;
            }
            let edge = [(1i64, 0i64), (0, 1), (-1, 0), (0, -1)].iter().any(|(dx, dy)| {
                let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                if nx < 0 || ny < 0 || nx >= size as i64 || ny >= size as i64 {
                    return true;
                }
                snapshot[(ny as u32 * size + nx as u32) as usize] != snapshot[i]
            });
            if edge {
                // softer outlines on textured models so the texture stays readable
                let k = if tex.is_some() { 0.75 } else { 0.55 };
                for c in 0..3 {
                    img.rgb[i * 3 + c] = (img.rgb[i * 3 + c] as f64 * k) as u8;
                }
            }
        }
    }
    img
}

/// 2x2 sheet: front | side / top | iso. All views use the same scale so sizes are comparable.
pub fn render_sheet(m: &Model, pose: &Pose, tile: u32, tex: Option<&Texture>) -> Image {
    let cells: Vec<Cell> = SHEET.iter().map(|v| Cell { model: m, pose: pose.clone(), view: *v, tex }).collect();
    render_grid(&cells, 2, tile, None).expect("no focus, cannot fail")
}

const SHEET: [View; 4] = [View::Front, View::Side, View::Top, View::Iso];

/// Projected 2D bounds (min, max) of the model in a view; with `only`, just those bones.
fn view_bounds(m: &Model, pose: &Pose, view: View, only: Option<&[bool]>) -> Option<([f64; 2], [f64; 2])> {
    let mats = bone_matrices(m, pose);
    let (r, u, _) = camera(view);
    let (mut min, mut max) = ([f64::MAX; 2], [f64::MIN; 2]);
    let mut any = false;
    for (bi, b) in m.bones.iter().enumerate() {
        if only.is_some_and(|o| !o[bi]) {
            continue;
        }
        for ci in 0..b.cubes.len() {
            for p in cube_corners(m, &mats, bi, ci) {
                let s = [dot(p, r), dot(p, u)];
                min = [min[0].min(s[0]), min[1].min(s[1])];
                max = [max[0].max(s[0]), max[1].max(s[1])];
                any = true;
            }
        }
    }
    any.then_some((min, max))
}

/// The bone and everything attached below it, as a mask over `m.bones`.
pub fn focus_mask(m: &Model, bone: &str) -> Option<Vec<bool>> {
    m.bone(bone)?;
    Some(m.bones.iter().map(|b| b.name == bone || m.ancestors(&b.name).iter().any(|a| a == bone)).collect())
}

/// One picture in a grid: a model in a pose, seen from one side.
pub struct Cell<'a> {
    pub model: &'a Model,
    pub pose: Pose,
    pub view: View,
    pub tex: Option<&'a Texture>,
}

/// Renders cells row by row, `cols` per row. All cells share one scale, and cells with the same
/// view share one centre, so sizes and motion can be compared directly. With `focus`, the camera
/// frames that bone and its children (other parts are still drawn, but may be cut off).
pub fn render_grid(cells: &[Cell], cols: u32, tile: u32, focus: Option<&str>) -> Result<Image, String> {
    let mut bounds: Vec<(View, [f64; 2], [f64; 2])> = Vec::new();
    for c in cells {
        let mask = match focus {
            Some(b) => match focus_mask(c.model, b) {
                Some(mk) => Some(mk),
                None => continue, // e.g. an older version without that bone
            },
            None => None,
        };
        if let Some((lo, hi)) = view_bounds(c.model, &c.pose, c.view, mask.as_deref()) {
            match bounds.iter_mut().find(|(v, ..)| *v == c.view) {
                Some((_, a, b)) => {
                    *a = [a[0].min(lo[0]), a[1].min(lo[1])];
                    *b = [b[0].max(hi[0]), b[1].max(hi[1])];
                }
                None => bounds.push((c.view, lo, hi)),
            }
        }
    }
    if let (Some(b), true) = (focus, bounds.is_empty()) {
        return Err(format!("Bone «{b}» gibt es nicht (oder er hat keine Würfel)"));
    }
    // a close-up gets a little more room around it than the whole model
    let fill = if focus.is_some() { 0.76 } else { 0.84 };
    let scale = bounds
        .iter()
        .map(|(_, lo, hi)| (tile as f64 * fill) / (hi[0] - lo[0]).max(hi[1] - lo[1]).max(1e-6))
        .fold(f64::MAX, f64::min);
    let scale = if scale == f64::MAX { None } else { Some(scale) };

    let cols = cols.max(1);
    let rows = (cells.len() as u32).div_ceil(cols).max(1);
    let (w, h) = (cols * tile, rows * tile);
    let mut out = Image { w, h, rgb: vec![0; (w * h * 3) as usize], bone: vec![0; (w * h) as usize], alpha: None };
    for (k, c) in cells.iter().enumerate() {
        let center = bounds.iter().find(|(v, ..)| *v == c.view).map(|(_, lo, hi)| [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0]);
        let img = render_view_at(c.model, &c.pose, c.view, tile, scale, center, c.tex);
        let (ox, oy) = ((k as u32 % cols) * tile, (k as u32 / cols) * tile);
        for y in 0..tile {
            for x in 0..tile {
                let si = (y * tile + x) as usize;
                let di = ((oy + y) * w + ox + x) as usize;
                out.rgb[di * 3..di * 3 + 3].copy_from_slice(&img.rgb[si * 3..si * 3 + 3]);
                out.bone[di] = img.bone[si];
            }
        }
    }
    // thin separator lines
    for c in 1..cols {
        for y in 0..h {
            let d = ((y * w + c * tile) as usize) * 3;
            out.rgb[d..d + 3].copy_from_slice(&[90, 95, 105]);
        }
    }
    for r in 1..rows {
        for x in 0..w {
            let d = ((r * tile * w + x) as usize) * 3;
            out.rgb[d..d + 3].copy_from_slice(&[90, 95, 105]);
        }
    }
    Ok(out)
}

/// What a preview should show; shared by `render` and the MCP tool `preview`.
pub struct PreviewOpts<'a> {
    /// sheet, front, side, top or iso
    pub view: &'a str,
    pub anim: Option<&'a str>,
    pub time: f64,
    /// 0 = single picture; otherwise this many evenly spaced moments of `anim`
    pub frames: u32,
    /// extra rotation per bone, added on top of the animation
    pub extra: &'a Pose,
    pub focus: Option<&'a str>,
    pub size: u32,
}

/// A model with its texture (`None` = flat colours per bone).
pub struct Shot<'a> {
    pub model: &'a Model,
    pub tex: Option<&'a Texture>,
}

/// Renders the current model, optionally next to an older version (`before`), and describes the
/// layout in German for the reader of the image.
pub fn preview(now: Shot, before: Option<Shot>, o: &PreviewOpts) -> Result<(Image, String), String> {
    let sheet = o.view == "sheet";
    let view = if sheet {
        View::Side
    } else {
        View::parse(o.view).ok_or_else(|| format!("Ansicht «{}»: erlaubt sind sheet, front, side, top, iso", o.view))?
    };
    for name in o.extra.keys() {
        if now.model.bone(name).is_none() {
            return Err(format!("Pose für unbekannten Bone «{name}».{}", crate::did_you_mean(name, now.model.bones.iter().map(|b| b.name.as_str()))));
        }
    }
    if let Some(f) = o.focus.filter(|f| now.model.bone(f).is_none()) {
        return Err(format!("Bone «{f}» gibt es nicht.{}", crate::did_you_mean(f, now.model.bones.iter().map(|b| b.name.as_str()))));
    }
    if o.frames > 0 && o.anim.is_none() {
        return Err("Für mehrere Bilder (frames) eine Animation angeben (anim)".into());
    }
    let frames = if o.frames > 0 { o.frames.clamp(2, 12) } else { 0 };

    // moments to show
    let first = o.anim.map(|n| now.model.animations.iter().find(|a| a.name == n).ok_or_else(|| format!("Animation «{n}» gibt es nicht.{}", crate::did_you_mean(n, now.model.animations.iter().map(|a| a.name.as_str())))));
    let first = first.transpose()?;
    let times: Vec<f64> = match (first, frames) {
        (Some(a), n) if n > 0 => {
            // a loop's end equals its start, so leave it out; one-shots show their last moment
            let steps = if a.loop_mode == crate::model::LoopMode::Loop { n } else { n - 1 };
            (0..n).map(|i| a.length * i as f64 / steps.max(1) as f64).collect()
        }
        _ => vec![o.time],
    };

    let shots: Vec<(&Shot, &str)> = match &before {
        Some(b) => vec![(b, "alt"), (&now, "neu")],
        None => vec![(&now, "")],
    };
    let mut cells = Vec::new();
    for (shot, label) in &shots {
        let anim = match o.anim {
            Some(n) => Some(
                shot.model
                    .animations
                    .iter()
                    .find(|a| a.name == n)
                    .ok_or_else(|| format!("Animation «{n}» fehlt in der Fassung «{label}»"))?,
            ),
            None => None,
        };
        for t in &times {
            let mut pose = anim.map(|a| crate::anim::pose_at(a, *t)).unwrap_or_default();
            for (bone, extra) in o.extra {
                let p = pose.entry(bone.clone()).or_default();
                for i in 0..3 {
                    p.rot[i] += extra.rot[i];
                }
            }
            let views: &[View] = if sheet && frames == 0 { &SHEET } else { std::slice::from_ref(&view) };
            for v in views {
                cells.push(Cell { model: shot.model, pose: pose.clone(), view: *v, tex: shot.tex });
            }
        }
    }
    let per_shot = (cells.len() / shots.len()) as u32;
    let cols = match (shots.len(), sheet && frames == 0) {
        (1, true) => 2,
        (1, false) if per_shot > 4 => per_shot.div_ceil(2),
        // two single pictures: side by side
        (2, _) if per_shot == 1 => 2,
        _ => per_shot,
    };
    let img = render_grid(&cells, cols, o.size, o.focus)?;

    let mut legend = Vec::new();
    let names = ["vorne", "von rechts (+x)", "von oben (vorne unten)", "schräg"];
    if sheet && frames == 0 {
        if before.is_some() {
            legend.push(format!("Oben die alte, unten die neue Fassung. Spalten: {}.", names.join(", ")));
        } else {
            legend.push("Bild: oben links vorne, oben rechts von rechts (+x), unten links von oben (vorne unten), unten rechts schräg.".into());
        }
    } else if frames > 0 {
        let ts: Vec<String> = times.iter().map(|t| format!("{t:.2}")).collect();
        let vname = if sheet { "von rechts (+x)".to_string() } else { o.view.to_string() };
        legend.push(format!(
            "Animation «{}», Ansicht {vname}, {} Bilder {} bei t = {} s. Alle Bilder mit derselben Kamera.",
            o.anim.unwrap_or_default(),
            frames,
            if before.is_some() { "pro Zeile (oben alt, unten neu)" } else { "zeilenweise von links nach rechts" },
            ts.join(", ")
        ));
    } else if before.is_some() {
        legend.push("Links die alte, rechts die neue Fassung, mit derselben Kamera.".into());
    }
    if let Some(f) = o.focus {
        legend.push(format!("Nahansicht: Bone «{f}» mit allem, was daran hängt."));
    }
    Ok((img, legend.join(" ")))
}

pub fn encode_png(img: &Image) -> anyhow::Result<Vec<u8>> {
    let mut buf = Vec::new();
    {
        let mut enc = png::Encoder::new(&mut buf, img.w, img.h);
        enc.set_depth(png::BitDepth::Eight);
        match &img.alpha {
            Some(a) => {
                enc.set_color(png::ColorType::Rgba);
                let px: Vec<u8> = img.rgb.chunks(3).zip(a).flat_map(|(c, a)| [c[0], c[1], c[2], *a]).collect();
                enc.write_header()?.write_image_data(&px)?;
            }
            None => {
                enc.set_color(png::ColorType::Rgb);
                enc.write_header()?.write_image_data(&img.rgb)?;
            }
        }
    }
    Ok(buf)
}

pub fn write_png(img: &Image, path: &std::path::Path) -> anyhow::Result<()> {
    crate::sandbox::write(path, encode_png(img)?)?;
    Ok(())
}

/// Parses `bone=x,y,z` (degrees).
pub fn parse_pose(items: &[String]) -> Result<Pose, String> {
    let mut p = Pose::new();
    for it in items {
        let (name, vals) = it.split_once('=').ok_or(format!("Pose «{it}»: erwartet bone=x,y,z"))?;
        let v: Vec<f64> = vals
            .split(',')
            .map(|s| s.trim().parse::<f64>())
            .collect::<Result<_, _>>()
            .map_err(|_| format!("Pose «{it}»: Zahlen erwartet"))?;
        if v.len() != 3 {
            return Err(format!("Pose «{it}»: genau drei Werte x,y,z"));
        }
        p.insert(name.to_string(), BonePose::rot([v[0], v[1], v[2]]));
    }
    Ok(p)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mob() -> Model {
        crate::compile(include_str!("../examples/test_mob.bf")).unwrap()
    }

    fn corners(m: &Model, pose: &Pose, bone: &str, cube: usize) -> [Vec3; 8] {
        let mats = bone_matrices(m, pose);
        cube_corners(m, &mats, m.bone_index(bone).unwrap(), cube)
    }

    fn close(a: Vec3, b: Vec3) -> bool {
        (0..3).all(|i| (a[i] - b[i]).abs() < 1e-6)
    }

    #[test]
    fn raising_the_arm_leaves_torso_and_head_in_place() {
        let m = mob();
        let rest = Pose::new();
        let mut raised = Pose::new();
        raised.insert("right_arm".into(), BonePose::rot([-90.0, 0.0, 0.0]));
        for (bone, cube) in [("body", 0), ("head", 0), ("head", 1), ("left_arm", 0)] {
            let a = corners(&m, &rest, bone, cube);
            let b = corners(&m, &raised, bone, cube);
            assert!(a.iter().zip(&b).all(|(p, q)| close(*p, *q)), "{bone} moved");
        }
        let a = corners(&m, &rest, "right_arm", 0);
        let b = corners(&m, &raised, "right_arm", 0);
        assert!(!a.iter().zip(&b).all(|(p, q)| close(*p, *q)), "arm did not move");
    }

    #[test]
    fn arm_swings_around_the_shoulder() {
        let m = mob();
        let mut raised = Pose::new();
        raised.insert("right_arm".into(), BonePose::rot([-90.0, 0.0, 0.0]));
        // the pivot (6, 22, 0) is a fixed point of the rotation
        let mats = bone_matrices(&m, &raised);
        let p = apply(&mats[m.bone_index("right_arm").unwrap()], [6.0, 22.0, 0.0]);
        assert!(close(p, [6.0, 22.0, 0.0]));
        // hand end (y = 12) is now horizontal at shoulder height
        let c = corners(&m, &raised, "right_arm", 0);
        let ys: Vec<f64> = c.iter().map(|p| p[1]).collect();
        let (lo, hi) = ys.iter().fold((f64::MAX, f64::MIN), |(l, h), y| (l.min(*y), h.max(*y)));
        assert!((hi - lo - 4.0).abs() < 1e-6, "arm should be 4 thick vertically, got {lo}..{hi}");
    }

    #[test]
    fn head_turn_takes_the_snout_along() {
        let m = mob();
        let mut turned = Pose::new();
        turned.insert("head".into(), BonePose::rot([0.0, 90.0, 0.0]));
        let rest = corners(&m, &Pose::new(), "head", 1);
        let now = corners(&m, &turned, "head", 1);
        // rotating 90° about Y around (0,24,0): (x, z) -> (z, -x)
        for (r, n) in rest.iter().zip(&now) {
            assert!(close(*n, [r[2], r[1], -r[0]]), "{r:?} -> {n:?}");
        }
        // torso stays
        assert!(close(corners(&m, &turned, "body", 0)[0], corners(&m, &Pose::new(), "body", 0)[0]));
    }

    #[test]
    fn front_view_shows_right_arm_on_image_left() {
        let m = mob();
        let img = render_view(&m, &Pose::new(), View::Front, 128, None, None);
        let arm = m.bone_index("right_arm").unwrap() as u16 + 1;
        let xs: Vec<u32> = (0..img.w * img.h)
            .filter(|i| img.bone[*i as usize] == arm)
            .map(|i| i % img.w)
            .collect();
        assert!(!xs.is_empty());
        let avg = xs.iter().sum::<u32>() as f64 / xs.len() as f64;
        assert!(avg < 64.0, "right arm should be on the left of the image, avg x = {avg}");
    }

    #[test]
    fn sheet_has_all_bones_visible() {
        let m = mob();
        let img = render_sheet(&m, &Pose::new(), 128, None);
        for i in 0..m.bones.len() {
            assert!(img.bone.contains(&(i as u16 + 1)), "bone {} not visible", m.bones[i].name);
        }
    }

    fn opts<'a>(view: &'a str, extra: &'a Pose) -> PreviewOpts<'a> {
        PreviewOpts { view, anim: None, time: 0.0, frames: 0, extra, focus: None, size: 96 }
    }

    fn count(img: &Image, m: &Model, bone: &str) -> usize {
        let id = m.bone_index(bone).unwrap() as u16 + 1;
        img.bone.iter().filter(|b| **b == id).count()
    }

    #[test]
    fn focus_frames_the_head_larger() {
        let m = mob();
        let none = Pose::new();
        let (whole, _) = preview(Shot { model: &m, tex: None }, None, &opts("front", &none)).unwrap();
        let o = PreviewOpts { focus: Some("head"), ..opts("front", &none) };
        let (close, legend) = preview(Shot { model: &m, tex: None }, None, &o).unwrap();
        assert!(count(&close, &m, "head") > 3 * count(&whole, &m, "head"));
        assert!(legend.contains("head"));
        let o = PreviewOpts { focus: Some("tail"), ..opts("front", &none) };
        assert!(preview(Shot { model: &m, tex: None }, None, &o).is_err());
    }

    #[test]
    fn frames_share_one_camera() {
        let m = mob();
        let none = Pose::new();
        let o = PreviewOpts { anim: Some("wave"), frames: 4, ..opts("front", &none) };
        let (img, legend) = preview(Shot { model: &m, tex: None }, None, &o).unwrap();
        assert_eq!((img.w, img.h), (4 * 96, 96));
        assert!(legend.contains("4 Bilder"));
        // the body does not move in "wave", so it sits on the same pixels in every frame
        let body = m.bone_index("body").unwrap() as u16 + 1;
        // bounding box of the body's pixels (the waving arm may hide some of them)
        let bbox = |k: u32| -> [u32; 4] {
            let px: Vec<(u32, u32)> =
                (0..img.h).flat_map(|y| (0..96).map(move |x| (x, y))).filter(|(x, y)| img.bone[(y * img.w + k * 96 + x) as usize] == body).collect();
            assert!(!px.is_empty());
            let xs = px.iter().map(|p| p.0);
            let ys = px.iter().map(|p| p.1);
            [xs.clone().min().unwrap(), xs.max().unwrap(), ys.clone().min().unwrap(), ys.max().unwrap()]
        };
        assert_eq!(bbox(0), bbox(2));
        // frames need an animation
        let o = PreviewOpts { frames: 4, ..opts("front", &none) };
        assert!(preview(Shot { model: &m, tex: None }, None, &o).is_err());
    }

    #[test]
    fn compare_puts_old_and_new_side_by_side() {
        let m = mob();
        let mut src = include_str!("../examples/test_mob.bf").to_string();
        src = src.replacen("bone head", "bone head rotate 0 40 0", 1);
        let old = crate::compile(&src).unwrap();
        let none = Pose::new();
        let (img, legend) = preview(Shot { model: &m, tex: None }, Some(Shot { model: &old, tex: None }), &opts("front", &none)).unwrap();
        assert_eq!((img.w, img.h), (2 * 96, 96));
        assert!(legend.contains("Links die alte"));
        let (sheet, _) = preview(Shot { model: &m, tex: None }, Some(Shot { model: &old, tex: None }), &opts("sheet", &none)).unwrap();
        assert_eq!((sheet.w, sheet.h), (4 * 96, 2 * 96));
    }

    #[test]
    fn pose_parsing() {
        let p = parse_pose(&["head=0,45,0".into()]).unwrap();
        assert_eq!(p["head"].rot, [0.0, 45.0, 0.0]);
        assert!(parse_pose(&["head=1,2".into()]).is_err());
        assert!(parse_pose(&["head".into()]).is_err());
    }
}
