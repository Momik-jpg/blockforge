//! Reads `.glb`/`.gltf` meshes (Bob, Sculta, Blender, Meshy …) and turns them into voxels, so a
//! smooth sculpture becomes Minecraft cubes or blocks.

use std::path::Path;

use anyhow::{anyhow, bail, ensure, Result};
use serde_json::Value;

use crate::geom::{add, cross, dot, norm, scale, sub};
use crate::model::Vec3;
use crate::render::{apply, ident, mul, Mat};
use crate::texture::Texture;
use crate::voxel::{Grid, MAX_CELLS};

pub struct Tri {
    pub p: [Vec3; 3],
    uv: [[f64; 2]; 3],
    /// vertex colours, already sRGB 0..255
    col: [[f64; 3]; 3],
    mat: usize,
}

struct Material {
    base: [f64; 3],
    tex: Option<usize>,
}

pub struct Mesh {
    pub tris: Vec<Tri>,
    mats: Vec<Material>,
    images: Vec<Option<Texture>>,
    pub notes: Vec<String>,
}

fn srgb(v: f64) -> f64 {
    let v = v.clamp(0.0, 1.0);
    255.0 * if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
}

fn us(v: &Value, k: &str) -> Option<usize> {
    v.get(k).and_then(|x| x.as_u64()).map(|x| x as usize)
}

pub fn load(path: &Path) -> Result<Mesh> {
    let b = crate::sandbox::read(path)?;
    let (json, bin): (Value, Option<Vec<u8>>) = if b.starts_with(b"glTF") {
        ensure!(b.len() >= 20, ".glb zu kurz");
        let rd = |o: usize| b.get(o..o + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize);
        let (mut o, mut json, mut bin) = (12, None, None);
        while let (Some(n), Some(t)) = (rd(o), rd(o + 4)) {
            let body = b.get(o + 8..(o + 8).saturating_add(n)).ok_or_else(|| anyhow!(".glb: Abschnitt endet zu früh"))?;
            match t {
                0x4E4F_534A => json = Some(serde_json::from_slice(body)?),
                0x004E_4942 if bin.is_none() => bin = Some(body.to_vec()),
                _ => {}
            }
            o += 8 + n.div_ceil(4) * 4;
        }
        (json.ok_or_else(|| anyhow!(".glb ohne JSON-Teil"))?, bin)
    } else {
        (serde_json::from_slice(&b).map_err(|e| anyhow!("weder .glb noch .gltf: {e}"))?, None)
    };
    let dir = path.parent().unwrap_or(Path::new("."));
    let uri = |u: &str| -> Result<Vec<u8>> {
        match u.split_once(";base64,") {
            Some((h, d)) if h.starts_with("data:") => crate::texture::from_base64(d),
            _ => crate::sandbox::read(&dir.join(u.replace("%20", " "))),
        }
    };
    let arr = |k: &str| json.get(k).and_then(|v| v.as_array()).cloned().unwrap_or_default();
    let mut buffers = Vec::new();
    for (i, u) in arr("buffers").iter().enumerate() {
        buffers.push(match u.get("uri").and_then(|u| u.as_str()) {
            Some(u) => uri(u)?,
            None if i == 0 => bin.clone().ok_or_else(|| anyhow!(".glb ohne Binärteil"))?,
            None => bail!("Puffer {i} fehlt"),
        });
    }
    let views = arr("bufferViews");
    let accs = arr("accessors");
    if let Some(r) = json.get("extensionsRequired").and_then(|r| r.as_array()) {
        for e in r.iter().filter_map(|e| e.as_str()) {
            ensure!(!e.contains("draco") && !e.contains("meshopt"), "das Netz ist mit {e} gepackt: ohne Kompression exportieren");
        }
    }
    // one accessor as rows of numbers
    let read = |i: usize| -> Result<Vec<Vec<f64>>> {
        let a = accs.get(i).ok_or_else(|| anyhow!("Accessor {i} fehlt"))?;
        let n = us(a, "count").unwrap_or(0);
        ensure!(n <= 20_000_000, "Netz zu gross ({n} Punkte)");
        let k = match a["type"].as_str() {
            Some("SCALAR") => 1,
            Some("VEC2") => 2,
            Some("VEC3") => 3,
            Some("VEC4") => 4,
            t => bail!("Accessor-Typ {t:?} nicht unterstützt"),
        };
        let ct = us(a, "componentType").unwrap_or(5126);
        let size = match ct {
            5120 | 5121 => 1,
            5122 | 5123 => 2,
            5125 | 5126 => 4,
            _ => bail!("componentType {ct} unbekannt"),
        };
        let Some(vi) = us(a, "bufferView") else { return Ok(vec![vec![0.0; k]; n]) };
        let v = views.get(vi).ok_or_else(|| anyhow!("bufferView {vi} fehlt"))?;
        let buf = buffers.get(us(v, "buffer").unwrap_or(0)).ok_or_else(|| anyhow!("Puffer fehlt"))?;
        let start = us(v, "byteOffset").unwrap_or(0) + us(a, "byteOffset").unwrap_or(0);
        let step = us(v, "byteStride").unwrap_or(k * size);
        let normed = a.get("normalized").and_then(|x| x.as_bool()).unwrap_or(false);
        ensure!(n == 0 || start.saturating_add(step.saturating_mul(n - 1)).saturating_add(k * size) <= buf.len(), "Accessor {i} liegt ausserhalb des Puffers");
        Ok((0..n)
            .map(|r| {
                (0..k)
                    .map(|c| {
                        let o = start + r * step + c * size;
                        let b = &buf[o..o + size];
                        let (v, max) = match ct {
                            5120 => (b[0] as i8 as f64, 127.0),
                            5121 => (b[0] as f64, 255.0),
                            5122 => (i16::from_le_bytes([b[0], b[1]]) as f64, 32767.0),
                            5123 => (u16::from_le_bytes([b[0], b[1]]) as f64, 65535.0),
                            5125 => (u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64, 1.0),
                            _ => (f32::from_le_bytes([b[0], b[1], b[2], b[3]]) as f64, 1.0),
                        };
                        if normed { (v / max).max(-1.0) } else { v }
                    })
                    .collect()
            })
            .collect())
    };
    let mut notes = Vec::new();
    let textures = arr("textures");
    let mut images = Vec::new();
    for (i, im) in arr("images").iter().enumerate() {
        let data = match (im.get("uri").and_then(|u| u.as_str()), us(im, "bufferView")) {
            (Some(u), _) => uri(u)?,
            (_, Some(vi)) => {
                let v = views.get(vi).ok_or_else(|| anyhow!("bufferView {vi} fehlt"))?;
                let o = us(v, "byteOffset").unwrap_or(0);
                buffers.get(us(v, "buffer").unwrap_or(0)).and_then(|b| b.get(o..o.saturating_add(us(v, "byteLength").unwrap_or(0)))).ok_or_else(|| anyhow!("Bild {i} liegt ausserhalb des Puffers"))?.to_vec()
            }
            _ => vec![],
        };
        images.push(match Texture::from_png(&data) {
            Ok(t) => Some(t),
            Err(_) => {
                notes.push(format!("Bild {i} ist kein PNG (JPEG/WebP wird nicht gelesen), dort gilt nur die Grundfarbe"));
                None
            }
        });
    }
    let mut mats: Vec<Material> = arr("materials")
        .iter()
        .map(|m| {
            let p = &m["pbrMetallicRoughness"];
            let c: Vec<f64> = p["baseColorFactor"].as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default();
            let g = |i: usize| c.get(i).copied().unwrap_or(1.0);
            let tex = us(&p["baseColorTexture"], "index").and_then(|t| textures.get(t)).and_then(|t| us(t, "source"));
            Material { base: [g(0), g(1), g(2)], tex }
        })
        .collect();
    mats.push(Material { base: [0.6; 3], tex: None }); // for faces without a material
    let none = mats.len() - 1;
    let nodes = arr("nodes");
    let meshes = arr("meshes");
    let local = |n: &Value| -> Mat {
        let v = |k: &str| -> Option<Vec<f64>> { n.get(k)?.as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).collect()) };
        if let Some(m) = v("matrix").filter(|m| m.len() == 16) {
            let mut o = ident();
            for r in 0..3 {
                for c in 0..4 {
                    o[r][c] = m[c * 4 + r];
                }
            }
            return o;
        }
        let t = v("translation").filter(|t| t.len() == 3).unwrap_or(vec![0.0; 3]);
        let q = v("rotation").filter(|t| t.len() == 4).unwrap_or(vec![0.0, 0.0, 0.0, 1.0]);
        let s = v("scale").filter(|t| t.len() == 3).unwrap_or(vec![1.0; 3]);
        let (x, y, z, w) = (q[0], q[1], q[2], q[3]);
        let r = [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y - z * w), 2.0 * (x * z + y * w)],
            [2.0 * (x * y + z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z - x * w)],
            [2.0 * (x * z - y * w), 2.0 * (y * z + x * w), 1.0 - 2.0 * (x * x + y * y)],
        ];
        let mut o = ident();
        for i in 0..3 {
            for c in 0..3 {
                o[i][c] = r[i][c] * s[c];
            }
            o[i][3] = t[i];
        }
        o
    };
    let scene = us(&json, "scene").unwrap_or(0);
    let roots: Vec<usize> = match arr("scenes").get(scene).and_then(|s| s["nodes"].as_array().cloned()) {
        Some(r) => r.iter().filter_map(|x| x.as_u64()).map(|x| x as usize).collect(),
        None => (0..nodes.len()).collect(),
    };
    let mut todo: Vec<(usize, Mat, usize)> = roots.into_iter().map(|r| (r, ident(), 0)).collect();
    let mut tris = Vec::new();
    while let Some((i, up, depth)) = todo.pop() {
        ensure!(depth < 512, "Knotenbaum zu tief (Schleife?)");
        let Some(n) = nodes.get(i) else { continue };
        let m = mul(&up, &local(n));
        for c in n["children"].as_array().into_iter().flatten().filter_map(|c| c.as_u64()) {
            todo.push((c as usize, m, depth + 1));
        }
        let Some(mesh) = us(n, "mesh").and_then(|k| meshes.get(k)) else { continue };
        for pr in mesh["primitives"].as_array().into_iter().flatten() {
            if us(pr, "mode").unwrap_or(4) != 4 {
                continue; // lines, points and strips have no volume here
            }
            let at = &pr["attributes"];
            let Some(pi) = us(at, "POSITION") else { continue };
            let pos: Vec<Vec3> = read(pi)?.into_iter().map(|v| apply(&m, [v[0], v[1], v[2]])).collect();
            let uv = us(at, "TEXCOORD_0").map(&read).transpose()?;
            let col = us(at, "COLOR_0").map(&read).transpose()?;
            let idx: Vec<usize> = match us(pr, "indices") {
                Some(k) => read(k)?.into_iter().map(|v| v[0] as usize).collect(),
                None => (0..pos.len()).collect(),
            };
            let mat = us(pr, "material").filter(|k| *k < none).unwrap_or(none);
            for t in idx.chunks_exact(3) {
                ensure!(t.iter().all(|k| *k < pos.len()), "Netz mit ungültigem Index");
                let g = |k: usize| t[k];
                tris.push(Tri {
                    p: [0, 1, 2].map(|k| pos[g(k)]),
                    uv: [0, 1, 2].map(|k| uv.as_ref().and_then(|u| u.get(g(k))).map_or([0.0; 2], |u| [u[0], u[1]])),
                    col: [0, 1, 2].map(|k| col.as_ref().and_then(|c| c.get(g(k))).map_or([1.0; 3], |c| [c[0], c[1], c[2]])),
                    mat,
                });
            }
        }
    }
    ensure!(!tris.is_empty(), "keine Dreiecke gefunden");
    ensure!(tris.iter().all(|t| t.p.iter().flatten().all(|v| v.is_finite())), "Netz enthält ungültige Zahlen");
    if json.get("skins").is_some() {
        notes.push("Das Netz hat ein Skelett: übernommen wird die Ruhepose, Animationen bleiben im Original".into());
    }
    Ok(Mesh { tris, mats, images, notes })
}

impl Mesh {
    /// Colour at barycentric coordinates of a triangle.
    fn color(&self, t: &Tri, w: [f64; 3]) -> [f64; 3] {
        let m = &self.mats[t.mat];
        let mix = |g: &dyn Fn(usize) -> f64| w[0] * g(0) + w[1] * g(1) + w[2] * g(2);
        let vc = [0, 1, 2].map(|c| mix(&|k| t.col[k][c]));
        if let Some(im) = m.tex.and_then(|i| self.images.get(i)).and_then(|i| i.as_ref()) {
            let (u, v) = (mix(&|k| t.uv[k][0]).rem_euclid(1.0), mix(&|k| t.uv[k][1]).rem_euclid(1.0));
            let c = im.get(((u * im.w as f64) as i64).min(im.w as i64 - 1), ((v * im.h as f64) as i64).min(im.h as i64 - 1));
            // the factor is linear light, the picture is sRGB
            return [0, 1, 2].map(|k| c[k] as f64 * srgb(m.base[k] * vc[k]) / 255.0);
        }
        [0, 1, 2].map(|k| srgb(m.base[k] * vc[k]))
    }

    /// Voxels: `height` = height of the result in model pixels, `cell` = size of one voxel.
    /// `front_plus_z` = the mesh looks towards +z (glTF rule); blockforge models look towards -z.
    pub fn voxels(&self, height: f64, cell: f64, front_plus_z: bool, hollow: bool) -> Result<Grid> {
        ensure!(height > 0.0 && cell > 0.0 && height.is_finite() && cell.is_finite(), "height und cell müssen grösser als 0 sein");
        let turn = |p: Vec3| if front_plus_z { [-p[0], p[1], -p[2]] } else { p };
        let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
        for p in self.tris.iter().flat_map(|t| t.p) {
            let p = turn(p);
            for k in 0..3 {
                lo[k] = lo[k].min(p[k]);
                hi[k] = hi[k].max(p[k]);
            }
        }
        let k = height / (hi[1] - lo[1]).max(1e-9);
        let n = [0, 1, 2].map(|a| ((((hi[a] - lo[a]) * k / cell) - 1e-6).ceil().max(1.0)) as usize);
        ensure!(n[0].saturating_mul(n[1]).saturating_mul(n[2]) <= MAX_CELLS.min(16 << 20), "Gitter {}x{}x{} ist zu gross: cell grösser wählen", n[0], n[1], n[2]);
        // odd or even: keep the middle of the model on the middle of the grid
        let mid = [0, 2].map(|a| (lo[a] + hi[a]) / 2.0);
        let origin = [-(n[0] as f64) * cell / 2.0, 0.0, -(n[2] as f64) * cell / 2.0];
        let mut g = Grid::new(n[0], n[1], n[2], cell, origin);
        let mut sum = vec![[0.0f64; 4]; g.fill.len()];
        let to = |p: Vec3| {
            let p = turn(p);
            [((p[0] - mid[0]) * k - origin[0]) / cell, (p[1] - lo[1]) * k / cell, ((p[2] - mid[1]) * k - origin[2]) / cell]
        };
        for t in &self.tris {
            let p = t.p.map(to);
            let long = (0..3).map(|i| { let d = sub(p[(i + 1) % 3], p[i]); dot(d, d).sqrt() }).fold(0.0, f64::max);
            let area = { let c = cross(sub(p[1], p[0]), sub(p[2], p[0])); dot(c, c).sqrt() / 2.0 };
            // points denser than the grid; pull them a little inside so a face on a cell border
            // does not fill the cell outside of it
            let steps = (long * 2.5).ceil().clamp(1.0, 4096.0) as usize;
            let nrm = if area > 1e-12 { norm(cross(sub(p[1], p[0]), sub(p[2], p[0]))) } else { [0.0; 3] };
            for i in 0..steps {
                for j in 0..(steps - i) {
                    // inside the triangle, never on its edge: an edge on a cell border is ambiguous
                    let (a, b) = ((i as f64 + 1.0 / 3.0) / steps as f64, (j as f64 + 1.0 / 3.0) / steps as f64);
                    let w = [1.0 - a - b, a, b];
                    let q = add(add(scale(p[0], w[0]), scale(p[1], w[1])), scale(p[2], w[2]));
                    let q = sub(q, scale(nrm, 0.05));
                    let c = [0, 1, 2].map(|k| (q[k].floor().max(0.0) as usize).min(n[k] - 1));
                    let i = g.idx(c[0], c[1], c[2]);
                    let col = self.color(t, w);
                    let e = &mut sum[i];
                    (0..3).for_each(|k| e[k] += col[k]);
                    e[3] += 1.0;
                }
            }
        }
        for (i, s) in sum.iter().enumerate() {
            if s[3] > 0.0 {
                g.fill[i] = true;
                g.color[i] = [(s[0] / s[3]) as u8, (s[1] / s[3]) as u8, (s[2] / s[3]) as u8, 255];
            }
        }
        if !hollow {
            solidify(&mut g);
        }
        Ok(g)
    }
}

/// Fills everything the outside air cannot reach; inner cells take the colour of their surface.
fn solidify(g: &mut Grid) {
    let (w, h, d) = (g.nx, g.ny, g.nz);
    let mut out = vec![false; g.fill.len()];
    let mut todo = Vec::new();
    let near = |x: usize, y: usize, z: usize| {
        let mut v = Vec::with_capacity(6);
        if x > 0 { v.push((x - 1, y, z)) }
        if x + 1 < w { v.push((x + 1, y, z)) }
        if y > 0 { v.push((x, y - 1, z)) }
        if y + 1 < h { v.push((x, y + 1, z)) }
        if z > 0 { v.push((x, y, z - 1)) }
        if z + 1 < d { v.push((x, y, z + 1)) }
        v
    };
    for z in 0..d {
        for y in 0..h {
            for x in 0..w {
                let i = g.idx(x, y, z);
                if (x == 0 || y == 0 || z == 0 || x + 1 == w || y + 1 == h || z + 1 == d) && !g.fill[i] && !out[i] {
                    out[i] = true;
                    todo.push((x, y, z));
                }
            }
        }
    }
    while let Some((x, y, z)) = todo.pop() {
        for (a, b, c) in near(x, y, z) {
            let j = g.idx(a, b, c);
            if !g.fill[j] && !out[j] {
                out[j] = true;
                todo.push((a, b, c));
            }
        }
    }
    let mut layer: Vec<(usize, usize, usize)> = Vec::new();
    for z in 0..d {
        for y in 0..h {
            for x in 0..w {
                if g.fill[g.idx(x, y, z)] {
                    layer.push((x, y, z));
                }
            }
        }
    }
    while !layer.is_empty() {
        let mut next = Vec::new();
        for (x, y, z) in layer {
            let c = g.color[g.idx(x, y, z)];
            for (a, b, e) in near(x, y, z) {
                let j = g.idx(a, b, e);
                if !g.fill[j] && !out[j] {
                    g.fill[j] = true;
                    g.color[j] = c;
                    next.push((a, b, e));
                }
            }
        }
        layer = next;
    }
}

/// Reduces the colours to `n` calm tones (k-means), so a sculpture does not turn into confetti.
pub fn calm(g: &mut Grid, n: usize) {
    let cells: Vec<usize> = (0..g.fill.len()).filter(|i| g.fill[*i]).collect();
    if n == 0 || cells.is_empty() {
        return;
    }
    let px: Vec<[f64; 3]> = cells.iter().map(|i| [0, 1, 2].map(|k| g.color[*i][k] as f64)).collect();
    let d2 = |a: &[f64; 3], b: &[f64; 3]| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>();
    // start with colours far apart from each other
    let mut c = vec![px[0]];
    while c.len() < n {
        let far = px.iter().map(|p| (c.iter().map(|q| d2(p, q)).fold(f64::MAX, f64::min), p)).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap();
        if far.0 < 16.0 {
            break;
        }
        c.push(*far.1);
    }
    let best = |c: &[[f64; 3]], p: &[f64; 3]| (0..c.len()).min_by(|a, b| d2(p, &c[*a]).total_cmp(&d2(p, &c[*b]))).unwrap();
    for _ in 0..12 {
        let mut s = vec![[0.0; 4]; c.len()];
        for p in &px {
            let e = &mut s[best(&c, p)];
            (0..3).for_each(|k| e[k] += p[k]);
            e[3] += 1.0;
        }
        for (q, e) in c.iter_mut().zip(&s) {
            if e[3] > 0.0 {
                *q = [e[0] / e[3], e[1] / e[3], e[2] / e[3]];
            }
        }
    }
    for (i, p) in cells.iter().zip(&px) {
        let q = c[best(&c, p)];
        g.color[*i] = [q[0].round() as u8, q[1].round() as u8, q[2].round() as u8, 255];
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_glb_comes_back_as_the_same_boxes() {
        let m = crate::compile("model t\nbone b\ncube a size 8 4 6 at 0 0 0 color #c83020\ncube k size 2 4 2 at 0 4 -2 color #2040c0\n").unwrap();
        let glb = crate::export::gltf::to_glb(&m, &crate::texture::generate(&m), 24.0).unwrap();
        let p = std::env::temp_dir().join("bf_mesh_test.glb");
        std::fs::write(&p, glb).unwrap();
        let g = load(&p).unwrap().voxels(8.0, 1.0, false, false).unwrap();
        assert_eq!((g.nx, g.ny, g.nz), (8, 8, 6));
        assert_eq!(g.count(), 8 * 4 * 6 + 2 * 4 * 2);
        let red = g.color[g.idx(0, 0, 0)];
        assert!(red[0] > 150 && red[2] < 90, "{red:?}");
        // the small tower stands at the front (-z)
        assert!(g.get(3, 7, 1) && !g.get(3, 7, 4));
        let t = load(&p).unwrap().voxels(8.0, 1.0, true, false).unwrap();
        assert!(!t.get(3, 7, 1) && t.get(3, 7, 4));
    }

    #[test]
    fn broken_glb_is_an_error() {
        let p = std::env::temp_dir().join("bf_mesh_bad.glb");
        for b in [&b"glTF"[..], b"glTF\x02\0\0\0\x20\0\0\0\xff\0\0\0JSON{}", b"{}", b"nix"] {
            std::fs::write(&p, b).unwrap();
            assert!(load(&p).is_err());
        }
    }

    #[test]
    fn calm_colours() {
        let mut g = Grid::new(10, 1, 1, 1.0, [0.0; 3]);
        for i in 0..10 {
            g.fill[i] = true;
            g.color[i] = if i < 5 { [200 + i as u8, 10, 10, 255] } else { [10, 10, 200 + i as u8, 255] };
        }
        calm(&mut g, 2);
        let s: std::collections::HashSet<_> = g.color.iter().collect();
        assert_eq!(s.len(), 2);
    }
}
