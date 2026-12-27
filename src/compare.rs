//! Reference image against model (the dragon's `b2m_diff.py`/`voxfit.py`): silhouette IoU per
//! view, with and without a soft edge tolerance, average colour difference, and a difference
//! image (grey = both, blue = missing in the model, red = model too much).
//! Alignment is automatic: the model is scaled so its projected height matches the reference
//! silhouette and put on the same ground line and centre (or fixed with `scale`).

use crate::geom::{dot, scale as vscale};
use crate::model::Model;
use crate::render::{Image, Pose};
use crate::studio::{self, Camera, Opts};
use crate::texture::Texture;

#[derive(Clone, Debug)]
pub struct Mask {
    pub w: u32,
    pub h: u32,
    pub on: Vec<bool>,
}

impl Mask {
    pub fn bbox(&self) -> Option<(u32, u32, u32, u32)> {
        let (mut x0, mut y0, mut x1, mut y1) = (u32::MAX, u32::MAX, 0, 0);
        for y in 0..self.h {
            for x in 0..self.w {
                if self.on[(y * self.w + x) as usize] {
                    x0 = x0.min(x);
                    y0 = y0.min(y);
                    x1 = x1.max(x);
                    y1 = y1.max(y);
                }
            }
        }
        (x0 <= x1).then_some((x0, y0, x1, y1))
    }

    /// Grow (`r` > 0) or shrink (`r` < 0) by `|r|` pixels (square neighbourhood, separable).
    pub fn morph(&self, r: i32) -> Mask {
        if r == 0 {
            return self.clone();
        }
        let grow = r > 0;
        let r = r.unsigned_abs() as i64;
        let (w, h) = (self.w as i64, self.h as i64);
        let pass = |src: &Vec<bool>, horiz: bool| -> Vec<bool> {
            let mut out = vec![false; src.len()];
            for y in 0..h {
                for x in 0..w {
                    let mut v = !grow;
                    for d in -r..=r {
                        let (nx, ny) = if horiz { (x + d, y) } else { (x, y + d) };
                        let s = if nx < 0 || ny < 0 || nx >= w || ny >= h { false } else { src[(ny * w + nx) as usize] };
                        if grow && s {
                            v = true;
                            break;
                        }
                        if !grow && !s {
                            v = false;
                            break;
                        }
                    }
                    out[(y * w + x) as usize] = v;
                }
            }
            out
        };
        let a = pass(&self.on, true);
        Mask { w: self.w, h: self.h, on: pass(&a, false) }
    }
}

/// Foreground of a reference image region: everything that is not background. Background =
/// transparent pixels, or pixels within `tol` (0..255) of the border colour that connect to the border.
pub fn reference_mask(img: &Texture, crop: (u32, u32, u32, u32), tol: f64) -> Mask {
    let (cx, cy, cw, ch) = crop;
    let has_alpha = img.rgba.chunks(4).any(|p| p[3] < 250);
    let mut border = Vec::new();
    for x in 0..cw {
        border.push(img.get((cx + x) as i64, cy as i64));
        border.push(img.get((cx + x) as i64, (cy + ch - 1) as i64));
    }
    for y in 0..ch {
        border.push(img.get(cx as i64, (cy + y) as i64));
        border.push(img.get((cx + cw - 1) as i64, (cy + y) as i64));
    }
    let med = |k: usize| {
        let mut v: Vec<u8> = border.iter().map(|p| p[k]).collect();
        v.sort();
        v[v.len() / 2] as f64
    };
    let bg = [med(0), med(1), med(2)];
    let near_bg = |p: [u8; 4]| {
        if has_alpha {
            p[3] < 128
        } else {
            ((p[0] as f64 - bg[0]).powi(2) + (p[1] as f64 - bg[1]).powi(2) + (p[2] as f64 - bg[2]).powi(2)).sqrt() <= tol
        }
    };
    // background = pixels like the border colour that are connected to the border (flood fill);
    // enclosed light areas (cream belly, highlights) stay foreground, holes are filled
    let mut bgm = vec![false; (cw * ch) as usize];
    let mut stack: Vec<(u32, u32)> = Vec::new();
    for x in 0..cw {
        stack.push((x, 0));
        stack.push((x, ch - 1));
    }
    for y in 0..ch {
        stack.push((0, y));
        stack.push((cw - 1, y));
    }
    while let Some((x, y)) = stack.pop() {
        let i = (y * cw + x) as usize;
        if bgm[i] || !near_bg(img.get((cx + x) as i64, (cy + y) as i64)) {
            continue;
        }
        bgm[i] = true;
        if x > 0 {
            stack.push((x - 1, y));
        }
        if y > 0 {
            stack.push((x, y - 1));
        }
        if x + 1 < cw {
            stack.push((x + 1, y));
        }
        if y + 1 < ch {
            stack.push((x, y + 1));
        }
    }
    let on: Vec<bool> = bgm.iter().map(|b| !b).collect();
    Mask { w: cw, h: ch, on }
}

#[derive(Clone, Debug)]
pub struct Result {
    pub view: String,
    pub iou: f64,
    pub iou_tol: f64,
    pub missing: usize,
    pub extra: usize,
    /// mean RGB distance (0..441) over pixels both cover; `None` without texture
    pub color_diff: Option<f64>,
    /// model pixels per image pixel used
    pub scale: f64,
    pub diff: Image,
}

/// Renders `m` like the reference region and compares.
#[allow(clippy::too_many_arguments)]
pub fn compare(
    m: &Model,
    tex: Option<&Texture>,
    pose: &Pose,
    cam_name: &str,
    cam: &Camera,
    reference: &Texture,
    crop: (u32, u32, u32, u32),
    bg_tol: f64,
    edge_tol: i32,
    fixed_scale: Option<f64>,
) -> anyhow::Result<Result> {
    let rmask = reference_mask(reference, crop, bg_tol);
    let (rx0, ry0, rx1, ry1) = rmask.bbox().ok_or_else(|| anyhow::anyhow!("{cam_name}: im Referenzbild kein Vordergrund gefunden"))?;
    let (w, h) = (crop.2, crop.3);
    // projected model bounds for this camera
    let (_, r, u) = cam.basis();
    let (mut a0, mut a1, mut b0, mut b1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for q in crate::geom::quads(m, pose) {
        for p in q.p {
            let (a, b) = (dot(p, r), dot(p, u));
            a0 = a0.min(a);
            a1 = a1.max(a);
            b0 = b0.min(b);
            b1 = b1.max(b);
        }
    }
    anyhow::ensure!(a1 > a0, "Modell ist leer");
    let k = fixed_scale.unwrap_or_else(|| (ry1 - ry0 + 1) as f64 / (b1 - b0).max(1e-6));
    let ref_cx = (rx0 + rx1 + 1) as f64 / 2.0;
    let ref_bottom = (ry1 + 1) as f64;
    let ca = (a0 + a1) / 2.0 - (ref_cx - w as f64 / 2.0) / k;
    let cb = b0 + (ref_bottom - h as f64 / 2.0) / k;
    let centre = crate::geom::add(vscale(r, ca), vscale(u, cb));
    let mut c2 = cam.clone();
    c2.center = Some(centre);
    c2.zoom = 1.0;
    let opts = Opts { lit: false, ao: 0.0, transparent: true, outlines: false, aa: 1, scale: Some(k), ..Default::default() };
    let img = studio::render(m, pose, &c2, w, h, tex, &opts);
    let alpha = img.alpha.clone().unwrap_or_default();
    let mmask = Mask { w, h, on: alpha.iter().map(|a| *a >= 128).collect() };
    let inner = rmask.morph(-edge_tol);
    let outer = rmask.morph(edge_tol);
    let (mut inter, mut uni, mut miss, mut extra, mut ign) = (0usize, 0usize, 0usize, 0usize, 0usize);
    let mut cd = 0.0;
    let mut cn = 0usize;
    let mut diff = Image { w, h, rgb: vec![0; (w * h * 3) as usize], bone: vec![0; (w * h) as usize], alpha: None };
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) as usize;
            let (a, b) = (rmask.on[i], mmask.on[i]);
            let rp = reference.get((crop.0 + x) as i64, (crop.1 + y) as i64);
            let faint = [0, 1, 2].map(|c| (rp[c] as f64 * 0.25 + 20.0) as u8);
            let px = match (a, b) {
                (true, true) => {
                    inter += 1;
                    uni += 1;
                    if tex.is_some() {
                        let d = (0..3).map(|c| (rp[c] as f64 - img.rgb[i * 3 + c] as f64).powi(2)).sum::<f64>().sqrt();
                        cd += d;
                        cn += 1;
                    }
                    [150, 150, 150]
                }
                (true, false) => {
                    uni += 1;
                    if inner.on[i] {
                        miss += 1;
                    } else {
                        ign += 1;
                    }
                    [40, 110, 255]
                }
                (false, true) => {
                    uni += 1;
                    if !outer.on[i] {
                        extra += 1;
                    } else {
                        ign += 1;
                    }
                    [255, 60, 50]
                }
                _ => faint,
            };
            diff.rgb[i * 3..i * 3 + 3].copy_from_slice(&px);
        }
    }
    let iou = inter as f64 / uni.max(1) as f64;
    let iou_tol = inter as f64 / (uni - ign).max(1) as f64;
    Ok(Result {
        view: cam_name.to_string(),
        iou,
        iou_tol,
        missing: miss,
        extra,
        color_diff: (cn > 0).then(|| cd / cn as f64),
        scale: k,
        diff,
    })
}

/// Places several difference images side by side.
pub fn side_by_side(imgs: &[&Image]) -> Image {
    let w: u32 = imgs.iter().map(|i| i.w).sum::<u32>() + 4 * imgs.len().saturating_sub(1) as u32;
    let h = imgs.iter().map(|i| i.h).max().unwrap_or(1);
    let mut out = Image { w, h, rgb: vec![30; (w * h * 3) as usize], bone: vec![0; (w * h) as usize], alpha: None };
    let mut ox = 0;
    for im in imgs {
        for y in 0..im.h {
            for x in 0..im.w {
                let s = ((y * im.w + x) * 3) as usize;
                let d = ((y * w + ox + x) * 3) as usize;
                out.rgb[d..d + 3].copy_from_slice(&im.rgb[s..s + 3]);
            }
        }
        ox += im.w + 4;
    }
    out
}
