//! Voxels to cubes: MagicaVoxel `.vox` import (Blockbench "Voxel Importer" plugin), carving a
//! model from reference views (the dragon's `carve.py`: visual hull + colours from the view that
//! looks at each face), and the greedy box merge both use. Every merged box gets per-face UVs with
//! one texel per voxel, so colours survive the merge exactly.

use crate::geom;
use crate::model::{Bone, Cube, FaceUv, Model, Uv, Vec3};
use crate::render::Pose;
use crate::studio::Camera;
use crate::texture::{self, Texture};

pub struct Grid {
    pub nx: usize,
    pub ny: usize,
    pub nz: usize,
    /// size of one voxel in model pixels
    pub cell: f64,
    /// model-space position of voxel (0,0,0)'s minimum corner
    pub origin: Vec3,
    pub fill: Vec<bool>,
    /// colour per voxel (used when no per-face colour function is given)
    pub color: Vec<[u8; 4]>,
}

impl Grid {
    pub fn new(nx: usize, ny: usize, nz: usize, cell: f64, origin: Vec3) -> Grid {
        let n = nx * ny * nz;
        Grid { nx, ny, nz, cell, origin, fill: vec![false; n], color: vec![[128, 128, 128, 255]; n] }
    }
    pub fn idx(&self, x: usize, y: usize, z: usize) -> usize {
        (z * self.ny + y) * self.nx + x
    }
    pub fn get(&self, x: i64, y: i64, z: i64) -> bool {
        if x < 0 || y < 0 || z < 0 || x >= self.nx as i64 || y >= self.ny as i64 || z >= self.nz as i64 {
            return false;
        }
        self.fill[self.idx(x as usize, y as usize, z as usize)]
    }
    pub fn count(&self) -> usize {
        self.fill.iter().filter(|f| **f).count()
    }
    pub fn centre(&self, x: usize, y: usize, z: usize) -> Vec3 {
        [
            self.origin[0] + (x as f64 + 0.5) * self.cell,
            self.origin[1] + (y as f64 + 0.5) * self.cell,
            self.origin[2] + (z as f64 + 0.5) * self.cell,
        ]
    }
}

/// Greedy merge into boxes: grow along x, then y, then z while every voxel is filled and unused.
pub fn greedy_boxes(g: &Grid) -> Vec<([usize; 3], [usize; 3])> {
    let mut used = vec![false; g.fill.len()];
    let mut out = Vec::new();
    for z in 0..g.nz {
        for y in 0..g.ny {
            for x in 0..g.nx {
                let i = g.idx(x, y, z);
                if !g.fill[i] || used[i] {
                    continue;
                }
                let free = |x: usize, y: usize, z: usize, used: &Vec<bool>| g.fill[g.idx(x, y, z)] && !used[g.idx(x, y, z)];
                let mut x1 = x + 1;
                while x1 < g.nx && free(x1, y, z, &used) {
                    x1 += 1;
                }
                let mut y1 = y + 1;
                'yl: while y1 < g.ny {
                    for xx in x..x1 {
                        if !free(xx, y1, z, &used) {
                            break 'yl;
                        }
                    }
                    y1 += 1;
                }
                let mut z1 = z + 1;
                'zl: while z1 < g.nz {
                    for yy in y..y1 {
                        for xx in x..x1 {
                            if !free(xx, yy, z1, &used) {
                                break 'zl;
                            }
                        }
                    }
                    z1 += 1;
                }
                for zz in z..z1 {
                    for yy in y..y1 {
                        for xx in x..x1 {
                            used[g.idx(xx, yy, zz)] = true;
                        }
                    }
                }
                out.push(([x, y, z], [x1, y1, z1]));
            }
        }
    }
    out
}

const NAMES: [&str; 6] = ["north", "east", "south", "west", "up", "down"];

/// Builds a model from a grid. `face_color(voxel, normal)` gives the colour seen on that voxel face;
/// faces fully covered by neighbours get no UV (GeckoLib then skips them).
pub fn to_model(g: &Grid, name: &str, face_color: &dyn Fn(usize, usize, usize, [i64; 3]) -> [u8; 4]) -> (Model, Texture) {
    let boxes = greedy_boxes(g);
    let dirs: [(&str, [i64; 3]); 6] = [
        ("north", [0, 0, -1]),
        ("east", [1, 0, 0]),
        ("south", [0, 0, 1]),
        ("west", [-1, 0, 0]),
        ("up", [0, 1, 0]),
        ("down", [0, -1, 0]),
    ];
    // per box face: size in voxels along the face's u/v axes
    struct F {
        bx: usize,
        name: &'static str,
        w: u32,
        h: u32,
        x: u32,
        y: u32,
    }
    let mut faces = Vec::new();
    for (bi, (a, b)) in boxes.iter().enumerate() {
        for (fname, d) in dirs {
            // visible if any voxel on this side has an empty neighbour
            let ax = d.iter().position(|v| *v != 0).unwrap();
            let layer = if d[ax] > 0 { b[ax] - 1 } else { a[ax] };
            let mut vis = false;
            let rng = |k: usize| if k == ax { layer..layer + 1 } else { a[k]..b[k] };
            'v: for z in rng(2) {
                for y in rng(1) {
                    for x in rng(0) {
                        if !g.get(x as i64 + d[0], y as i64 + d[1], z as i64 + d[2]) {
                            vis = true;
                            break 'v;
                        }
                    }
                }
            }
            if !vis {
                continue;
            }
            let face = match fname {
                "north" => crate::model::Face::NegZ,
                "south" => crate::model::Face::PosZ,
                "east" => crate::model::Face::PosX,
                "west" => crate::model::Face::NegX,
                "up" => crate::model::Face::PosY,
                _ => crate::model::Face::NegY,
            };
            let ((ua, _), (va, _)) = texture::axes(face);
            faces.push(F { bx: bi, name: fname, w: (b[ua] - a[ua]) as u32, h: (b[va] - a[va]) as u32, x: 0, y: 0 });
        }
    }
    // shelf pack, 1 texel per voxel, no border needed (nearest sampling, exact texel rects)
    let area: u64 = faces.iter().map(|f| f.w as u64 * f.h as u64).sum();
    let widest = faces.iter().map(|f| f.w).max().unwrap_or(1);
    let mut width = 16u32;
    while (width as u64) * (width as u64) < area * 5 / 4 || width < widest {
        width *= 2;
    }
    let mut order: Vec<usize> = (0..faces.len()).collect();
    order.sort_by_key(|&i| (std::cmp::Reverse(faces[i].h), std::cmp::Reverse(faces[i].w)));
    let (mut x, mut y, mut row) = (0u32, 0u32, 0u32);
    for i in order {
        if x + faces[i].w > width {
            x = 0;
            y += row;
            row = 0;
        }
        faces[i].x = x;
        faces[i].y = y;
        x += faces[i].w;
        row = row.max(faces[i].h);
    }
    let height = (y + row).max(1).next_power_of_two().max(16);
    let mut cubes: Vec<Cube> = boxes
        .iter()
        .enumerate()
        .map(|(i, (a, b))| Cube {
            name: format!("v{i}"),
            from: [0, 1, 2].map(|k| g.origin[k] + a[k] as f64 * g.cell),
            size: [0, 1, 2].map(|k| (b[k] - a[k]) as f64 * g.cell),
            pivot: None,
            rotation: [0.0; 3],
            inflate: 0.0,
            mirror: false,
            uv: Uv::PerFace(Vec::new()),
            line: None,
        })
        .collect();
    for f in &faces {
        if let Uv::PerFace(l) = &mut cubes[f.bx].uv {
            l.push(FaceUv { name: f.name.into(), uv: [f.x as f64, f.y as f64], size: [f.w as f64, f.h as f64], rotation: 0 });
        }
    }
    for c in cubes.iter_mut() {
        if let Uv::PerFace(l) = &mut c.uv {
            l.sort_by_key(|f| NAMES.iter().position(|n| *n == f.name).unwrap_or(9));
        }
    }
    let model = Model {
        name: name.to_string(),
        tex_w: width,
        tex_h: height,
        bones: vec![Bone { name: "body".into(), parent: None, pivot: [0.0, 0.0, 0.0], rotation: [0.0; 3], cubes, locators: Vec::new(), line: None }],
        has_mesh: false,
        animations: Vec::new(),
        look: Default::default(),
    };
    // paint: every texel -> the voxel on that face
    let mut tex = Texture::new(width, height);
    for q in geom::quads(&model, &Pose::new()) {
        let n = [q.n[0].round() as i64, q.n[1].round() as i64, q.n[2].round() as i64];
        geom::each_texel(&q, 1.0, 1.0, |tx, ty, p, _, _| {
            let v = [0, 1, 2].map(|k| ((p[k] - g.origin[k]) / g.cell - n[k] as f64 * 0.5).floor() as i64);
            if (0..3).any(|k| v[k] < 0) || v[0] >= g.nx as i64 || v[1] >= g.ny as i64 || v[2] >= g.nz as i64 {
                return;
            }
            let c = face_color(v[0] as usize, v[1] as usize, v[2] as usize, n);
            tex.set(tx, ty, c);
        });
    }
    (model, tex)
}

/// Upper bound for voxel grids (carve, vox): 64 million cells.
pub const MAX_CELLS: usize = 64 << 20;

/// MagicaVoxel `.vox` (first model). MagicaVoxel z is up: x -> x, z -> y, y -> z (front = -y).
pub fn read_vox(bytes: &[u8], cell: f64) -> anyhow::Result<Grid> {
    anyhow::ensure!(bytes.len() > 8 && &bytes[0..4] == b"VOX ", "keine MagicaVoxel-Datei (Kopf «VOX » fehlt)");
    let rd = |o: usize| u32::from_le_bytes([bytes[o], bytes[o + 1], bytes[o + 2], bytes[o + 3]]) as usize;
    let mut size = None;
    let mut voxels: Vec<[u8; 4]> = Vec::new();
    let mut palette: Option<Vec<[u8; 4]>> = None;
    let mut o = 8;
    while o + 12 <= bytes.len() {
        let id = &bytes[o..o + 4];
        let n = rd(o + 4);
        let body = o + 12;
        anyhow::ensure!(body + n <= bytes.len(), ".vox: Abschnitt {} zu kurz", String::from_utf8_lossy(id));
        match id {
            b"MAIN" => {
                o = body + n; // children follow directly
                continue;
            }
            b"SIZE" if size.is_none() => {
                anyhow::ensure!(n >= 12, ".vox: SIZE zu kurz");
                size = Some((rd(body), rd(body + 4), rd(body + 8)));
            }
            b"XYZI" if voxels.is_empty() => {
                anyhow::ensure!(n >= 4, ".vox: XYZI zu kurz");
                let k = rd(body);
                anyhow::ensure!(k <= (n - 4) / 4, ".vox: XYZI nennt {k} Voxel, enthält aber weniger");
                for i in 0..k {
                    let p = body + 4 + i * 4;
                    voxels.push([bytes[p], bytes[p + 1], bytes[p + 2], bytes[p + 3]]);
                }
            }
            b"RGBA" if n >= 1020 => {
                let mut pal = vec![[0u8; 4]; 256];
                for i in 0..255 {
                    let p = body + i * 4;
                    pal[i + 1] = [bytes[p], bytes[p + 1], bytes[p + 2], bytes[p + 3]];
                }
                palette = Some(pal);
            }
            _ => {}
        }
        o = body + n; // children (scene graph) are walked as siblings
    }
    let (sx, sy, sz) = size.ok_or_else(|| anyhow::anyhow!(".vox ohne SIZE"))?;
    anyhow::ensure!(sx > 0 && sy > 0 && sz > 0 && sx <= 2048 && sy <= 2048 && sz <= 2048, ".vox: Grösse {sx}x{sy}x{sz} ausserhalb 1..2048");
    anyhow::ensure!(sx * sy * sz <= MAX_CELLS, ".vox: {sx}x{sy}x{sz} Zellen sind zu viele (höchstens {MAX_CELLS})");
    let pal = palette.unwrap_or_else(default_palette);
    // model: x = vox x (centred), y = vox z, z = -(vox y) so MagicaVoxel's front (-y) is our front (-z)
    let mut g = Grid::new(sx, sz, sy, cell, [-(sx as f64) * cell / 2.0, 0.0, -(sy as f64) * cell / 2.0]);
    for v in voxels {
        if v[1] as usize >= sy {
            continue;
        }
        let (x, y, z) = (v[0] as usize, v[2] as usize, sy - 1 - v[1] as usize);
        if x < g.nx && y < g.ny && z < g.nz {
            let i = g.idx(x, y, z);
            g.fill[i] = true;
            let c = pal[v[3] as usize];
            g.color[i] = [c[0], c[1], c[2], 255];
        }
    }
    Ok(g)
}

fn default_palette() -> Vec<[u8; 4]> {
    // MagicaVoxel default palette is not embedded; a neutral ramp keeps colours distinguishable
    (0..256u32).map(|i| {
        let h = (i * 37) % 256;
        [(h as u8).wrapping_mul(3), (h as u8).wrapping_mul(5), (h as u8).wrapping_mul(7), 255]
    }).collect()
}

/// One reference view for carving.
pub struct View {
    pub name: String,
    pub cam: Camera,
    pub img: Texture,
    pub crop: (u32, u32, u32, u32),
}

pub struct CarveOpts {
    /// model height in model pixels
    pub height: f64,
    pub cell: f64,
    /// background tolerance for the masks (0..255)
    pub bg_tol: f64,
    /// pixels a voxel may lie outside a silhouette and still survive
    pub slack: i32,
}

/// Visual hull from 1..6 views, coloured from the view facing each voxel face.
pub fn carve(views: &[View], o: &CarveOpts, name: &str) -> anyhow::Result<(Model, Texture, Vec<String>)> {
    use crate::compare::{reference_mask, Mask};
    anyhow::ensure!(!views.is_empty(), "mindestens eine Ansicht (front, side, top …) nötig");
    let mut log = Vec::new();
    let masks: Vec<Mask> = views.iter().map(|v| reference_mask(&v.img, v.crop, o.bg_tol).morph(o.slack)).collect();
    let bbs: Vec<(u32, u32, u32, u32)> = masks
        .iter()
        .zip(views)
        .map(|(m, v)| m.bbox().ok_or_else(|| anyhow::anyhow!("Ansicht {}: kein Vordergrund", v.name)))
        .collect::<anyhow::Result<_>>()?;
    // extents in model pixels from the aspect ratios
    let find = |n: &str| views.iter().position(|v| v.name == n);
    let asp = |i: usize| {
        let (x0, y0, x1, y1) = bbs[i];
        (x1 - x0 + 1) as f64 / (y1 - y0 + 1) as f64
    };
    let hgt = o.height;
    let width = find("front").or(find("back")).map(|i| hgt * asp(i));
    let depth = find("side").or(find("right")).or(find("left")).map(|i| hgt * asp(i));
    let (wx, dz) = match (width, depth, find("top").or(find("bottom"))) {
        (Some(w), Some(d), _) => (w, d),
        (Some(w), None, Some(t)) => (w, w / asp(t)),
        (None, Some(d), Some(t)) => (d * asp(t), d),
        (Some(w), None, None) => (w, w),
        (None, Some(d), None) => (d, d),
        (None, None, Some(t)) => (hgt * asp(t), hgt),
        _ => (hgt, hgt),
    };
    let nx = (wx / o.cell).round().max(1.0) as usize;
    let ny = (hgt / o.cell).round().max(1.0) as usize;
    let nz = (dz / o.cell).round().max(1.0) as usize;
    anyhow::ensure!(
        nx.saturating_mul(ny).saturating_mul(nz) <= MAX_CELLS,
        "Gitter {nx}x{ny}x{nz} ist zu gross (höchstens {MAX_CELLS} Zellen): --cell grösser oder --height kleiner wählen"
    );
    let mut g = Grid::new(nx, ny, nz, o.cell, [-(nx as f64) * o.cell / 2.0, 0.0, -(nz as f64) * o.cell / 2.0]);
    log.push(format!("Gitter {nx}x{ny}x{nz} Zellen à {} px (Modell {:.1} x {:.1} x {:.1})", o.cell, wx, hgt, dz));
    // projection of a model point into each view's crop, fitted per axis to the silhouette box
    let lo = g.origin;
    let hi = [lo[0] + nx as f64 * o.cell, lo[1] + ny as f64 * o.cell, lo[2] + nz as f64 * o.cell];
    let corners: Vec<Vec3> = (0..8).map(|k| [if k & 1 == 0 { lo[0] } else { hi[0] }, if k & 2 == 0 { lo[1] } else { hi[1] }, if k & 4 == 0 { lo[2] } else { hi[2] }]).collect();
    let projs: Vec<_> = views
        .iter()
        .zip(&bbs)
        .map(|(v, bb)| {
            let (_, r, u) = v.cam.basis();
            let a: Vec<f64> = corners.iter().map(|p| geom::dot(*p, r)).collect();
            let b: Vec<f64> = corners.iter().map(|p| geom::dot(*p, u)).collect();
            let (a0, a1) = (a.iter().cloned().fold(f64::MAX, f64::min), a.iter().cloned().fold(f64::MIN, f64::max));
            let (b0, b1) = (b.iter().cloned().fold(f64::MAX, f64::min), b.iter().cloned().fold(f64::MIN, f64::max));
            let (x0, y0, x1, y1) = (bb.0 as f64, bb.1 as f64, bb.2 as f64 + 1.0, bb.3 as f64 + 1.0);
            (r, u, a0, a1, b0, b1, x0, y0, x1, y1)
        })
        .collect();
    let to_px = |vi: usize, p: Vec3| -> (f64, f64) {
        let (r, u, a0, a1, b0, b1, x0, y0, x1, y1) = projs[vi];
        let (a, b) = (geom::dot(p, r), geom::dot(p, u));
        (x0 + (a - a0) / (a1 - a0).max(1e-9) * (x1 - x0), y1 - (b - b0) / (b1 - b0).max(1e-9) * (y1 - y0))
    };
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                let c = g.centre(x, y, z);
                let inside = (0..views.len()).all(|vi| {
                    let (px, py) = to_px(vi, c);
                    let m = &masks[vi];
                    let (ix, iy) = (px.floor() as i64, py.floor() as i64);
                    ix >= 0 && iy >= 0 && ix < m.w as i64 && iy < m.h as i64 && m.on[(iy as u32 * m.w + ix as u32) as usize]
                });
                if inside {
                    let i = g.idx(x, y, z);
                    g.fill[i] = true;
                }
            }
        }
    }
    log.push(format!("{} Voxel nach dem Schnitzen", g.count()));
    // depth maps per view: nearest voxel per pixel (for visibility of colours)
    let depth: Vec<Vec<f64>> = (0..views.len())
        .map(|vi| {
            let (w, h) = (masks[vi].w, masks[vi].h);
            let mut d = vec![f64::MAX; (w * h) as usize];
            let (f, _, _) = views[vi].cam.basis();
            for z in 0..nz {
                for y in 0..ny {
                    for x in 0..nx {
                        if !g.fill[g.idx(x, y, z)] {
                            continue;
                        }
                        let c = g.centre(x, y, z);
                        let (px, py) = to_px(vi, c);
                        let (ix, iy) = (px.floor() as i64, py.floor() as i64);
                        if ix < 0 || iy < 0 || ix >= w as i64 || iy >= h as i64 {
                            continue;
                        }
                        let k = (iy as u32 * w + ix as u32) as usize;
                        d[k] = d[k].min(geom::dot(c, f));
                    }
                }
            }
            d
        })
        .collect();
    let cell = o.cell;
    let colour = |x: usize, y: usize, z: usize, n: [i64; 3]| -> [u8; 4] {
        let c = g.centre(x, y, z);
        let nf = [n[0] as f64, n[1] as f64, n[2] as f64];
        let p = geom::add(c, geom::scale(nf, cell * 0.5));
        let mut best: Option<([u8; 4], f64)> = None;
        let mut any: Option<([u8; 4], f64)> = None;
        for (vi, v) in views.iter().enumerate() {
            let (f, _, _) = v.cam.basis();
            let facing = -geom::dot(f, nf);
            let (px, py) = to_px(vi, p);
            let (ix, iy) = (px.floor() as i64, py.floor() as i64);
            let (w, h) = (masks[vi].w, masks[vi].h);
            if ix < 0 || iy < 0 || ix >= w as i64 || iy >= h as i64 {
                continue;
            }
            let k = (iy as u32 * w + ix as u32) as usize;
            let mut px = v.img.get((v.crop.0 as i64) + ix, (v.crop.1 as i64) + iy);
            px[3] = 255;
            let visible = geom::dot(c, f) <= depth[vi][k] + cell * 1.01;
            if visible && facing > 0.3 && best.as_ref().is_none_or(|b| facing > b.1) {
                best = Some((px, facing));
            }
            // fallback for faces no view looks at (undersides, inner walls): the most frontal view
            // that sees this voxel at all, else any view
            let score = facing + if visible { 2.0 } else { 0.0 };
            if any.as_ref().is_none_or(|b| score > b.1) {
                any = Some((px, score));
            }
        }
        if best.is_none() {
            best = any;
        }
        best.map(|b| b.0).unwrap_or([120, 120, 120, 255])
    };
    let (m, t) = to_model(&g, name, &colour);
    log.push(format!("{} Würfel nach dem Zusammenfassen", m.bones[0].cubes.len()));
    Ok((m, t, log))
}
