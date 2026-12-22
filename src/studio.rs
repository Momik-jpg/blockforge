//! Studio renderer: the Blender replacement for checking models without a GPU.
//! Free camera (yaw/pitch like the web viewer), close-ups (centre + zoom), optional lighting,
//! screen-space ambient occlusion, transparent background, supersampling and turntables.
//! Orthographic like Blockbench's and Minecraft's item views, z-buffered, alpha cutout.

use crate::geom::{self, add, cross, dot, norm, scale, sub};
use crate::model::{Model, Vec3};
use crate::render::{Image, Pose};
use crate::texture::Texture;

#[derive(Clone, Debug)]
pub struct Camera {
    /// Degrees around the up axis. 0 = looking at the front (-z face), 90 = from the mob's right (+x).
    pub yaw: f64,
    /// Degrees above the horizon (positive looks down onto the model).
    pub pitch: f64,
    /// Point the view is centred on (model pixels); `None` = centre of the model's bounds.
    pub center: Option<Vec3>,
    /// 1 = whole model fits; 3 = three times closer.
    pub zoom: f64,
}

impl Camera {
    pub fn new(yaw: f64, pitch: f64) -> Camera {
        Camera { yaw, pitch, center: None, zoom: 1.0 }
    }

    /// Named views: front, back, right/side, left, top, bottom, iso (front-right-above, like Blockbench).
    pub fn named(name: &str) -> Option<Camera> {
        Some(match name {
            "front" => Camera::new(0.0, 0.0),
            "back" => Camera::new(180.0, 0.0),
            "side" | "right" => Camera::new(90.0, 0.0),
            "left" => Camera::new(-90.0, 0.0),
            "top" => Camera::new(0.0, 90.0),
            "bottom" => Camera::new(0.0, -90.0),
            "iso" => Camera::new(45.0, 30.0),
            "iso-left" => Camera::new(-45.0, 30.0),
            "iso-back" => Camera::new(135.0, 30.0),
            // the blockforge web viewer start view Momik checks against (slightly from the front-left)
            "viewer" => Camera::new(-30.0, 12.0),
            _ => return None,
        })
    }

    /// `yaw,pitch` or a name.
    pub fn parse(s: &str) -> Option<Camera> {
        if let Some(c) = Camera::named(s) {
            return Some(c);
        }
        let v: Vec<f64> = s.split(',').map(|x| x.trim().parse().ok()).collect::<Option<_>>()?;
        if v.len() == 2 { Some(Camera::new(v[0], v[1])) } else { None }
    }

    /// (forward, right, up) unit vectors in editor space.
    pub fn basis(&self) -> (Vec3, Vec3, Vec3) {
        let (y, p) = (self.yaw.to_radians(), self.pitch.to_radians());
        // camera sits at -z (in front of the mob) for yaw 0 and looks towards +z
        let pos = [y.sin() * p.cos(), p.sin(), -y.cos() * p.cos()];
        let f = scale(pos, -1.0);
        let up_hint = if p.cos().abs() < 1e-6 { [0.0, 0.0, if p > 0.0 { 1.0 } else { -1.0 }] } else { [0.0, 1.0, 0.0] };
        // for top/bottom views, keep the front at the bottom of the image like the old renderer
        let up_hint = if p.cos().abs() < 1e-6 {
            let fwd = [-y.sin(), 0.0, y.cos()];
            if p > 0.0 { fwd } else { scale(fwd, -1.0) }
        } else {
            up_hint
        };
        let r = norm(cross(f, up_hint));
        let u = cross(r, f);
        (f, r, u)
    }
}

#[derive(Clone, Debug)]
pub struct Opts {
    /// false = flat texture colours like Minecraft's fullbright / the blockforge viewer.
    pub lit: bool,
    /// 0 = off; otherwise screen-space AO strength 0..1.
    pub ao: f64,
    /// Transparent background (RGBA PNG).
    pub transparent: bool,
    pub background: [u8; 3],
    /// Darken pixels where the visible face changes.
    pub outlines: bool,
    /// Supersampling factor (1..4).
    pub aa: u32,
    /// Fixed scale (image pixels per model pixel); `None` = fit.
    pub scale: Option<f64>,
}

impl Default for Opts {
    fn default() -> Self {
        Opts { lit: true, ao: 0.0, transparent: false, background: [36, 39, 46], outlines: true, aa: 1, scale: None }
    }
}

struct Tri {
    p: [Vec3; 3],
    uv: Option<[[f64; 2]; 3]>,
    n: Vec3,
    color: [u8; 3],
    id: u32,
    bone: u16,
}

/// Pixels per model pixel that fit the posed model into `size` for this camera.
pub fn fit_scale(m: &Model, pose: &Pose, cam: &Camera, size: u32) -> f64 {
    let (_, r, u) = cam.basis();
    let (mut a, mut b) = ([f64::MAX; 2], [f64::MIN; 2]);
    for q in geom::quads(m, pose) {
        for p in q.p {
            let s = [dot(p, r), dot(p, u)];
            a = [a[0].min(s[0]), a[1].min(s[1])];
            b = [b[0].max(s[0]), b[1].max(s[1])];
        }
    }
    let span = (b[0] - a[0]).max(b[1] - a[1]).max(1e-6);
    size as f64 * 0.86 / span
}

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

/// Renders one image of `w` x `h` pixels.
pub fn render(m: &Model, pose: &Pose, cam: &Camera, w: u32, h: u32, tex: Option<&Texture>, o: &Opts) -> Image {
    // supersampling never grows the internal buffer past 8192 px a side
    let aa = o.aa.clamp(1, 4).min((8192 / w.max(h).max(1)).max(1));
    let (sw, sh) = (w * aa, h * aa);
    let (f, r, u) = cam.basis();
    let quads = geom::quads(m, pose);
    let mut tris = Vec::new();
    let (lo, hi) = geom::bounds(m, pose);
    let centre = cam.center.unwrap_or(scale(add(lo, hi), 0.5));
    for (k, q) in quads.iter().enumerate() {
        let s: Vec<Vec3> = q.p.iter().map(|p| {
            let d = sub(*p, centre);
            [dot(d, r), dot(d, u), dot(d, f)]
        }).collect();
        let color = PALETTE[q.bone % PALETTE.len()];
        for t in [[0usize, 1, 2], [0, 2, 3]] {
            tris.push(Tri {
                p: [s[t[0]], s[t[1]], s[t[2]]],
                uv: q.uv.map(|uv| [uv[t[0]], uv[t[1]], uv[t[2]]]),
                n: q.n,
                color,
                id: k as u32 + 1,
                bone: q.bone as u16 + 1,
            });
        }
    }
    let base = o.scale.map(|s| s * aa as f64).unwrap_or_else(|| fit_scale(m, pose, &Camera { center: None, ..cam.clone() }, sw.min(sh)));
    let k = base * cam.zoom.max(0.01);
    let n = (sw * sh) as usize;
    let mut depth = vec![f64::MAX; n];
    let mut fid = vec![0u32; n];
    let mut bone = vec![0u16; n];
    let mut col = vec![[0f64; 3]; n];
    let mut nrm = vec![[0f64; 3]; n];
    let mut emit = vec![false; n];
    let (sx, sy) = match tex {
        Some(t) => (t.w as f64 / m.tex_w.max(1) as f64, t.h as f64 / m.tex_h.max(1) as f64),
        None => (1.0, 1.0),
    };
    for t in &tris {
        let px = t.p.map(|p| [sw as f64 / 2.0 + p[0] * k, sh as f64 / 2.0 - p[1] * k, p[2]]);
        let [a, b, c] = px;
        let area = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        if area.abs() < 1e-12 {
            continue;
        }
        let x0 = a[0].min(b[0]).min(c[0]).floor().max(0.0) as i64;
        let x1 = a[0].max(b[0]).max(c[0]).ceil().min(sw as f64 - 1.0) as i64;
        let y0 = a[1].min(b[1]).min(c[1]).floor().max(0.0) as i64;
        let y1 = a[1].max(b[1]).max(c[1]).ceil().min(sh as f64 - 1.0) as i64;
        for y in y0..=y1 {
            for x in x0..=x1 {
                let (fx, fy) = (x as f64 + 0.5, y as f64 + 0.5);
                let w0 = ((b[0] - fx) * (c[1] - fy) - (b[1] - fy) * (c[0] - fx)) / area;
                let w1 = ((c[0] - fx) * (a[1] - fy) - (c[1] - fy) * (a[0] - fx)) / area;
                let w2 = 1.0 - w0 - w1;
                if w0 < -1e-9 || w1 < -1e-9 || w2 < -1e-9 {
                    continue;
                }
                let z = w0 * a[2] + w1 * b[2] + w2 * c[2];
                let i = (y as u32 * sw + x as u32) as usize;
                if z >= depth[i] - 1e-7 {
                    continue;
                }
                let (rgb, glow) = match (tex, t.uv) {
                    (Some(tx), Some(uv)) => {
                        let uu = w0 * uv[0][0] + w1 * uv[1][0] + w2 * uv[2][0];
                        let vv = w0 * uv[0][1] + w1 * uv[1][1] + w2 * uv[2][1];
                        let (ix, iy) = ((uu * sx).floor() as i64, (vv * sy).floor() as i64);
                        let texel = tx.get(ix, iy);
                        if texel[3] < 128 {
                            continue;
                        }
                        ([texel[0] as f64, texel[1] as f64, texel[2] as f64], tx.glows(ix, iy))
                    }
                    (Some(_), None) => continue, // face without UV is not drawn (GeckoLib skips it)
                    _ => ([t.color[0] as f64, t.color[1] as f64, t.color[2] as f64], false),
                };
                depth[i] = z;
                fid[i] = t.id;
                bone[i] = t.bone;
                col[i] = rgb;
                nrm[i] = t.n;
                emit[i] = glow;
            }
        }
    }

    // lighting
    let key = norm([0.45, 1.0, -0.7]);
    let fill = norm([-0.6, 0.3, 0.5]);
    let mut shade = vec![1.0f64; n];
    if o.lit {
        for i in 0..n {
            if fid[i] == 0 || emit[i] {
                continue;
            }
            let nn = nrm[i];
            // two-sided so thin planes are lit from both sides
            let dk = dot(nn, key);
            let d1 = if dk >= 0.0 { dk } else { -dk * 0.35 };
            let d2 = dot(nn, fill).max(0.0);
            shade[i] = 0.50 + 0.42 * d1 + 0.12 * d2;
        }
    }
    // screen-space AO: neighbours that are closer to the camera darken the pixel
    if o.ao > 0.0 {
        let rad_model = 2.0f64; // model pixels
        let rad = (rad_model * k).max(2.0);
        let dirs: Vec<(f64, f64)> = (0..12).map(|j| {
            let a = j as f64 * std::f64::consts::TAU / 12.0;
            (a.cos(), a.sin())
        }).collect();
        let mut occ = vec![0.0f64; n];
        for y in 0..sh as i64 {
            for x in 0..sw as i64 {
                let i = (y as u32 * sw + x as u32) as usize;
                if fid[i] == 0 || emit[i] {
                    continue;
                }
                let mut acc = 0.0f64;
                let mut cnt = 0.0f64;
                for (dx, dy) in &dirs {
                    for step in [0.35, 0.7, 1.0] {
                        let (nx, ny) = ((x as f64 + dx * rad * step) as i64, (y as f64 + dy * rad * step) as i64);
                        if nx < 0 || ny < 0 || nx >= sw as i64 || ny >= sh as i64 {
                            cnt += 1.0;
                            continue;
                        }
                        let j = (ny as u32 * sw + nx as u32) as usize;
                        cnt += 1.0;
                        if fid[j] == 0 {
                            continue;
                        }
                        let dz = depth[i] - depth[j]; // >0: neighbour is in front
                        if dz > 0.15 && dz < rad_model * 2.5 {
                            acc += 1.0 - dz / (rad_model * 2.5);
                        }
                    }
                }
                occ[i] = (acc / cnt.max(1.0) * 2.2).min(1.0);
            }
        }
        for i in 0..n {
            shade[i] *= 1.0 - o.ao.clamp(0.0, 1.0) * occ[i];
        }
    }

    let mut rgba = vec![0u8; n * 4];
    for i in 0..n {
        if fid[i] == 0 {
            if !o.transparent {
                rgba[i * 4..i * 4 + 3].copy_from_slice(&o.background);
                rgba[i * 4 + 3] = 255;
            }
            continue;
        }
        let s = if emit[i] { 1.0 } else { shade[i] };
        for c in 0..3 {
            rgba[i * 4 + c] = (col[i][c] * s).round().clamp(0.0, 255.0) as u8;
        }
        rgba[i * 4 + 3] = 255;
    }
    if o.outlines {
        let thick = aa as i64;
        let snap = fid.clone();
        for y in 0..sh as i64 {
            for x in 0..sw as i64 {
                let i = (y as u32 * sw + x as u32) as usize;
                if snap[i] == 0 {
                    continue;
                }
                let edge = [(thick, 0), (0, thick), (-thick, 0), (0, -thick)].iter().any(|(dx, dy)| {
                    let (nx, ny) = (x + dx, y + dy);
                    nx < 0 || ny < 0 || nx >= sw as i64 || ny >= sh as i64 || {
                        let j = (ny as u32 * sw + nx as u32) as usize;
                        snap[j] != snap[i] && (snap[j] == 0 || (depth[j] - depth[i]).abs() > 0.05 || dot(nrm[i], nrm[j]) < 0.99)
                    }
                });
                if edge {
                    for c in 0..3 {
                        rgba[i * 4 + c] = (rgba[i * 4 + c] as f64 * 0.72) as u8;
                    }
                }
            }
        }
    }
    downsample(rgba, bone, sw, sh, aa, o.transparent)
}

fn downsample(rgba: Vec<u8>, bone: Vec<u16>, sw: u32, sh: u32, aa: u32, transparent: bool) -> Image {
    let (w, h) = (sw / aa, sh / aa);
    let mut out = Image { w, h, rgb: vec![0; (w * h * 3) as usize], bone: vec![0; (w * h) as usize], alpha: None };
    let mut alpha = vec![0u8; (w * h) as usize];
    for y in 0..h {
        for x in 0..w {
            let mut acc = [0u32; 4];
            let mut b = 0u16;
            for dy in 0..aa {
                for dx in 0..aa {
                    let i = ((y * aa + dy) * sw + x * aa + dx) as usize;
                    let a = rgba[i * 4 + 3] as u32;
                    for c in 0..3 {
                        acc[c] += rgba[i * 4 + c] as u32 * a;
                    }
                    acc[3] += a;
                    if bone[i] != 0 {
                        b = bone[i];
                    }
                }
            }
            let o = (y * w + x) as usize;
            let cnt = aa * aa;
            for c in 0..3 {
                out.rgb[o * 3 + c] = if acc[3] > 0 { (acc[c] / acc[3]) as u8 } else { 0 };
            }
            alpha[o] = (acc[3] / cnt) as u8;
            out.bone[o] = b;
        }
    }
    if transparent {
        out.alpha = Some(alpha);
    }
    out
}

/// Several cameras side by side in a grid (`cols` per row), all with the same scale.
pub fn sheet(m: &Model, pose: &Pose, cams: &[Camera], tile: u32, cols: u32, tex: Option<&Texture>, o: &Opts) -> Image {
    let cols = cols.max(1).min(cams.len().max(1) as u32);
    let rows = (cams.len() as u32).div_ceil(cols);
    // a sheet stays below 64 megapixels: big tiles shrink when there are many of them
    let max_tile = (((1u64 << 26) / (cols as u64 * rows.max(1) as u64)) as f64).sqrt() as u32;
    let tile = tile.min(max_tile.max(16));
    let sc = o.scale.unwrap_or_else(|| cams.iter().map(|c| fit_scale(m, pose, &Camera { center: None, ..c.clone() }, tile)).fold(f64::MAX, f64::min));
    let (w, h) = (tile * cols, tile * rows);
    let mut out = Image { w, h, rgb: vec![0; (w * h * 3) as usize], bone: vec![0; (w * h) as usize], alpha: None };
    let mut alpha = if o.transparent { Some(vec![0u8; (w * h) as usize]) } else { None };
    for (k, c) in cams.iter().enumerate() {
        let img = render(m, pose, c, tile, tile, tex, &Opts { scale: Some(sc), ..o.clone() });
        let (ox, oy) = ((k as u32 % cols) * tile, (k as u32 / cols) * tile);
        for y in 0..tile {
            for x in 0..tile {
                let si = (y * tile + x) as usize;
                let di = ((oy + y) * w + ox + x) as usize;
                out.rgb[di * 3..di * 3 + 3].copy_from_slice(&img.rgb[si * 3..si * 3 + 3]);
                out.bone[di] = img.bone[si];
                if let (Some(a), Some(sa)) = (alpha.as_mut(), img.alpha.as_ref()) {
                    a[di] = sa[si];
                }
            }
        }
    }
    if !o.transparent && cols > 1 {
        for y in 0..h {
            for c in 1..cols {
                let d = ((y * w + c * tile) as usize) * 3;
                out.rgb[d..d + 3].copy_from_slice(&[90, 95, 105]);
            }
        }
        for x in 0..w {
            for r in 1..rows {
                let d = (((r * tile) * w + x) as usize) * 3;
                out.rgb[d..d + 3].copy_from_slice(&[90, 95, 105]);
            }
        }
    }
    out.alpha = alpha;
    out
}

/// `n` cameras evenly around the model at the given pitch, starting at `start` yaw.
pub fn turntable(n: u32, pitch: f64, start: f64) -> Vec<Camera> {
    (0..n.max(1)).map(|i| Camera::new(start + 360.0 * i as f64 / n.max(1) as f64, pitch)).collect()
}
