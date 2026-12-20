//! World-space geometry shared by the toolbox: cube transforms, face quads with their texels,
//! and a small ray caster against all cubes (for AO baking and visibility).

use crate::model::{Cube, Face, Model, Vec3};
use crate::render::{self, Mat, Pose, FACES};
use crate::texture;

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn scale(a: Vec3, k: f64) -> Vec3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: Vec3, b: Vec3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn len(a: Vec3) -> f64 {
    dot(a, a).sqrt()
}
pub fn norm(a: Vec3) -> Vec3 {
    let l = len(a);
    if l < 1e-12 { [0.0, 0.0, 0.0] } else { scale(a, 1.0 / l) }
}

/// Local transform of a cube (its own rotation around its pivot), like `render::cube_corners`.
pub fn cube_local(c: &Cube) -> Mat {
    if c.is_rotated() {
        let center = [c.from[0] + c.size[0] / 2.0, c.from[1] + c.size[1] / 2.0, c.from[2] + c.size[2] / 2.0];
        render::around(c.pivot.unwrap_or(center), c.rotation)
    } else {
        render::ident()
    }
}

/// World matrix of every cube: `[bone][cube]`.
pub fn cube_matrices(m: &Model, pose: &Pose) -> Vec<Vec<Mat>> {
    let bm = render::bone_matrices(m, pose);
    m.bones
        .iter()
        .enumerate()
        .map(|(bi, b)| b.cubes.iter().map(|c| render::mul(&bm[bi], &cube_local(c))).collect())
        .collect()
}

/// Inverse of an affine 4x4 (3x3 part may contain scale).
pub fn inverse(m: &Mat) -> Mat {
    let a = [[m[0][0], m[0][1], m[0][2]], [m[1][0], m[1][1], m[1][2]], [m[2][0], m[2][1], m[2][2]]];
    let det = a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1]) - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
        + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0]);
    let d = if det.abs() < 1e-12 { 1e-12 } else { det };
    let inv = [
        [
            (a[1][1] * a[2][2] - a[1][2] * a[2][1]) / d,
            (a[0][2] * a[2][1] - a[0][1] * a[2][2]) / d,
            (a[0][1] * a[1][2] - a[0][2] * a[1][1]) / d,
        ],
        [
            (a[1][2] * a[2][0] - a[1][0] * a[2][2]) / d,
            (a[0][0] * a[2][2] - a[0][2] * a[2][0]) / d,
            (a[0][2] * a[1][0] - a[0][0] * a[1][2]) / d,
        ],
        [
            (a[1][0] * a[2][1] - a[1][1] * a[2][0]) / d,
            (a[0][1] * a[2][0] - a[0][0] * a[2][1]) / d,
            (a[0][0] * a[1][1] - a[0][1] * a[1][0]) / d,
        ],
    ];
    let t = [m[0][3], m[1][3], m[2][3]];
    let mut r = render::ident();
    for i in 0..3 {
        for j in 0..3 {
            r[i][j] = inv[i][j];
        }
        r[i][3] = -(inv[i][0] * t[0] + inv[i][1] * t[1] + inv[i][2] * t[2]);
    }
    r
}

pub fn apply_dir(m: &Mat, d: Vec3) -> Vec3 {
    [
        m[0][0] * d[0] + m[0][1] * d[1] + m[0][2] * d[2],
        m[1][0] * d[0] + m[1][1] * d[1] + m[1][2] * d[2],
        m[2][0] * d[0] + m[2][1] * d[1] + m[2][2] * d[2],
    ]
}

/// One visible face of a cube in world space.
#[derive(Clone, Debug)]
pub struct Quad {
    pub bone: usize,
    pub cube: usize,
    pub face: Face,
    /// Corners in `render::FACES` order.
    pub p: [Vec3; 4],
    /// Texel coordinates (UV units) of the 4 corners; `None` when the face has no UV.
    pub uv: Option<[[f64; 2]; 4]>,
    /// Outward unit normal (zero for degenerate faces).
    pub n: Vec3,
    /// Corners in the cube's own (unrotated, unposed) space.
    pub local: [Vec3; 4],
}

/// All faces of all cubes (inflate included), posed.
pub fn quads(m: &Model, pose: &Pose) -> Vec<Quad> {
    let mats = render::bone_matrices(m, pose);
    let mut out = Vec::new();
    for (bi, b) in m.bones.iter().enumerate() {
        for (ci, c) in b.cubes.iter().enumerate() {
            let w = render::cube_corners(m, &mats, bi, ci);
            let center = scale(w.iter().fold([0.0; 3], |a, p| add(a, *p)), 1.0 / 8.0);
            let lo = [c.from[0] - c.inflate, c.from[1] - c.inflate, c.from[2] - c.inflate];
            let to = c.to();
            let hi = [to[0] + c.inflate, to[1] + c.inflate, to[2] + c.inflate];
            let lc = |k: usize| {
                [
                    if k & 1 == 0 { lo[0] } else { hi[0] },
                    if k & 2 == 0 { lo[1] } else { hi[1] },
                    if k & 4 == 0 { lo[2] } else { hi[2] },
                ]
            };
            for (face, idx) in FACES {
                let p = idx.map(|k| w[k]);
                let mut n = norm(cross(sub(p[1], p[0]), sub(p[3], p[0])));
                let fc = scale(add(add(p[0], p[1]), add(p[2], p[3])), 0.25);
                if dot(n, sub(fc, center)) < 0.0 {
                    n = scale(n, -1.0);
                }
                // zero-thickness cubes: both faces point away from the "center" ambiguously; use the face axis
                if c.size.iter().any(|s| s.abs() < 1e-9) {
                    let ax = match face {
                        Face::PosX => [1.0, 0.0, 0.0],
                        Face::NegX => [-1.0, 0.0, 0.0],
                        Face::PosY => [0.0, 1.0, 0.0],
                        Face::NegY => [0.0, -1.0, 0.0],
                        Face::PosZ => [0.0, 0.0, 1.0],
                        Face::NegZ => [0.0, 0.0, -1.0],
                    };
                    let full = render::mul(&mats[bi], &cube_local(c));
                    n = norm(apply_dir(&full, ax));
                }
                out.push(Quad {
                    bone: bi,
                    cube: ci,
                    face,
                    p,
                    uv: texture::corner_uvs(c, face, idx),
                    n,
                    local: idx.map(lc),
                });
            }
        }
    }
    out
}

/// Texel rect (integer, in texture pixels) covered by a quad's UVs: (x0, y0, w, h).
pub fn texel_rect(uv: &[[f64; 2]; 4], sx: f64, sy: f64) -> (i64, i64, i64, i64) {
    let (mut u0, mut v0, mut u1, mut v1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for c in uv {
        u0 = u0.min(c[0]);
        v0 = v0.min(c[1]);
        u1 = u1.max(c[0]);
        v1 = v1.max(c[1]);
    }
    let x0 = (u0 * sx).round() as i64;
    let y0 = (v0 * sy).round() as i64;
    let x1 = (u1 * sx).round() as i64;
    let y1 = (v1 * sy).round() as i64;
    (x0, y0, (x1 - x0).max(0), (y1 - y0).max(0))
}

/// Calls `f(tx, ty, world_point, s, t)` for every texel centre of a quad. `s`/`t` run 0..1 from
/// corner 0 along corner 1 / corner 3. Works for any of the 4 UV orientations (flips included).
pub fn each_texel(q: &Quad, sx: f64, sy: f64, mut f: impl FnMut(i64, i64, Vec3, f64, f64)) {
    let Some(uv) = q.uv else { return };
    let (x0, y0, w, h) = texel_rect(&uv, sx, sy);
    if w == 0 || h == 0 {
        return;
    }
    // uv(s,t) = uv0 + s*(uv1-uv0) + t*(uv3-uv0)  (the quad's UVs form a parallelogram)
    let a = [(uv[1][0] - uv[0][0]) * sx, (uv[1][1] - uv[0][1]) * sy];
    let b = [(uv[3][0] - uv[0][0]) * sx, (uv[3][1] - uv[0][1]) * sy];
    let det = a[0] * b[1] - a[1] * b[0];
    if det.abs() < 1e-12 {
        return;
    }
    let o = [uv[0][0] * sx, uv[0][1] * sy];
    for ty in y0..y0 + h {
        for tx in x0..x0 + w {
            let d = [tx as f64 + 0.5 - o[0], ty as f64 + 0.5 - o[1]];
            let s = (d[0] * b[1] - d[1] * b[0]) / det;
            let t = (a[0] * d[1] - a[1] * d[0]) / det;
            let s = s.clamp(0.0, 1.0);
            let t = t.clamp(0.0, 1.0);
            let p = add(q.p[0], add(scale(sub(q.p[1], q.p[0]), s), scale(sub(q.p[3], q.p[0]), t)));
            f(tx, ty, p, s, t);
        }
    }
}

/// Oriented boxes of all cubes for ray casting.
pub struct Caster {
    /// world -> cube-local matrix, local box lo/hi, world centre, bounding radius, (bone, cube)
    boxes: Vec<(Mat, Vec3, Vec3, Vec3, f64, (usize, usize))>,
}

impl Caster {
    /// `min_thick`: zero-thickness planes get this thickness so rays can hit them.
    pub fn new(m: &Model, pose: &Pose, min_thick: f64) -> Caster {
        let cm = cube_matrices(m, pose);
        let mut boxes = Vec::new();
        for (bi, b) in m.bones.iter().enumerate() {
            for (ci, c) in b.cubes.iter().enumerate() {
                let mut lo = [0.0; 3];
                let mut hi = [0.0; 3];
                let to = c.to();
                for a in 0..3 {
                    lo[a] = c.from[a].min(to[a]) - c.inflate;
                    hi[a] = c.from[a].max(to[a]) + c.inflate;
                    if hi[a] - lo[a] < min_thick {
                        let mid = (lo[a] + hi[a]) / 2.0;
                        lo[a] = mid - min_thick / 2.0;
                        hi[a] = mid + min_thick / 2.0;
                    }
                }
                let mm = &cm[bi][ci];
                let centre = render::apply(mm, scale(add(lo, hi), 0.5));
                let r = len(sub(hi, lo)) / 2.0;
                boxes.push((inverse(mm), lo, hi, centre, r, (bi, ci)));
            }
        }
        Caster { boxes }
    }

    /// Indices of boxes whose bounding sphere comes within `reach` of point `p`.
    pub fn near(&self, p: Vec3, reach: f64) -> Vec<usize> {
        (0..self.boxes.len())
            .filter(|&i| len(sub(self.boxes[i].3, p)) < reach + self.boxes[i].4)
            .collect()
    }

    pub fn owner(&self, i: usize) -> (usize, usize) {
        self.boxes[i].5
    }

    /// Nearest hit distance along `d` (unit) from `o`, among `cands`, up to `max`.
    pub fn hit(&self, cands: &[usize], o: Vec3, d: Vec3, max: f64) -> Option<f64> {
        let mut best: Option<f64> = None;
        for &i in cands {
            let (inv, lo, hi, _, _, _) = &self.boxes[i];
            let lo_ = render::apply(inv, o);
            let ld = apply_dir(inv, d);
            let (mut tn, mut tf) = (f64::MIN, f64::MAX);
            let mut ok = true;
            for a in 0..3 {
                if ld[a].abs() < 1e-12 {
                    if lo_[a] < lo[a] || lo_[a] > hi[a] {
                        ok = false;
                        break;
                    }
                } else {
                    let t1 = (lo[a] - lo_[a]) / ld[a];
                    let t2 = (hi[a] - lo_[a]) / ld[a];
                    tn = tn.max(t1.min(t2));
                    tf = tf.min(t1.max(t2));
                }
            }
            if !ok || tf < tn.max(0.0) {
                continue;
            }
            let t = tn.max(0.0);
            if t < max && best.is_none_or(|b| t < b) {
                best = Some(t);
            }
        }
        best
    }
}

/// Fixed cosine-weighted hemisphere directions around +z (Fibonacci spiral).
pub fn hemisphere(n: usize) -> Vec<Vec3> {
    (0..n)
        .map(|k| {
            let k = k as f64 + 0.5;
            let phi = k * std::f64::consts::PI * (3.0 - 5f64.sqrt());
            let r = (k / n as f64).sqrt();
            [r * phi.cos(), r * phi.sin(), (1.0 - r * r).max(0.0).sqrt()]
        })
        .collect()
}

/// An orthonormal basis (t1, t2) perpendicular to `n`.
pub fn basis(n: Vec3) -> (Vec3, Vec3) {
    let a = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let t1 = norm(cross(n, a));
    (t1, cross(n, t1))
}

/// Axis-aligned bounds of the posed model.
pub fn bounds(m: &Model, pose: &Pose) -> (Vec3, Vec3) {
    let mats = render::bone_matrices(m, pose);
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for (bi, b) in m.bones.iter().enumerate() {
        for ci in 0..b.cubes.len() {
            for p in render::cube_corners(m, &mats, bi, ci) {
                for a in 0..3 {
                    lo[a] = lo[a].min(p[a]);
                    hi[a] = hi[a].max(p[a]);
                }
            }
        }
    }
    if lo[0] > hi[0] {
        return ([0.0; 3], [0.0; 3]);
    }
    (lo, hi)
}
