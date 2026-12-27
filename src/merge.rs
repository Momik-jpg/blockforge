//! Merging models (the dragon's `zusammenbau.py`, Blockbench "merge project"): a base and any
//! number of parts become one model. Textures are stacked below each other, UVs shifted,
//! bones with the same name and pivot are shared (so a part can hang its cubes into the base's
//! `body`), other name clashes are renamed `<part>_<bone>`. Cut boxes remove base cubes whose
//! centre lies inside (the part replaces that region). Animations are merged per name.

use std::collections::HashMap;

use crate::geom;
use crate::model::{Model, Uv, Vec3};
use crate::render::{self, Pose};
use crate::scene::Scene;
use crate::texture::Texture;

pub struct Part {
    pub name: String,
    pub scene: Scene,
}

pub struct Merged {
    pub scene: Scene,
    pub log: Vec<String>,
}

fn texel_k(s: &Scene) -> f64 {
    s.tex.w as f64 / s.model.tex_w.max(1) as f64
}

fn upscale(t: &Texture, f: u32) -> Texture {
    if f == 1 {
        return t.clone();
    }
    let mut o = Texture::new(t.w * f, t.h * f);
    let mut emit = Vec::new();
    if !t.emit.is_empty() {
        emit = vec![0; (o.w * o.h) as usize];
    }
    for y in 0..o.h {
        for x in 0..o.w {
            let c = t.get((x / f) as i64, (y / f) as i64);
            o.set(x as i64, y as i64, c);
            if !emit.is_empty() && t.glows((x / f) as i64, (y / f) as i64) {
                emit[(y * o.w + x) as usize] = 1;
            }
        }
    }
    o.emit = emit;
    o
}

fn same(a: Vec3, b: Vec3) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() < 1e-3)
}

/// `cuts` apply to the base (first part): its cubes with the centre inside any box are dropped.
pub fn merge(parts: Vec<Part>, cuts: &[[f64; 6]], name: &str) -> anyhow::Result<Merged> {
    anyhow::ensure!(!parts.is_empty(), "nichts zum Zusammensetzen");
    let mut log = Vec::new();
    let k = parts.iter().map(|p| texel_k(&p.scene)).fold(1.0f64, f64::max).round().max(1.0) as u32;
    let width_px = parts.iter().map(|p| p.scene.tex.w * (k as f64 / texel_k(&p.scene)).round() as u32).max().unwrap_or(16);
    let mut out = Model {
        name: name.to_string(),
        tex_w: width_px / k,
        tex_h: 0,
        bones: Vec::new(),
        has_mesh: false,
        animations: Vec::new(),
        look: Default::default(),
    };
    out.look.density = 1;
    let mut stack: Vec<(Texture, u32)> = Vec::new(); // texture (in k px per UV) and its v offset in UV units
    let mut voff: u32 = 0;
    for (pi, part) in parts.iter().enumerate() {
        let mut m = part.scene.model.clone();
        let ks = texel_k(&part.scene);
        let f = (k as f64 / ks).round();
        anyhow::ensure!(
            (f * ks - k as f64).abs() < 1e-6,
            "Teil {}: Texturdichte {ks} passt nicht ganzzahlig zu {k}; vorher `repack --density` angleichen",
            part.name
        );
        // cut boxes on the base
        if pi == 0 && !cuts.is_empty() {
            let mats = render::bone_matrices(&m, &Pose::new());
            let before: usize = m.bones.iter().map(|b| b.cubes.len()).sum();
            for (bi, b) in m.bones.iter_mut().enumerate() {
                b.cubes.retain(|c| {
                    let mid = [c.from[0] + c.size[0] / 2.0, c.from[1] + c.size[1] / 2.0, c.from[2] + c.size[2] / 2.0];
                    let w = render::apply(&mats[bi], render::apply(&geom::cube_local(c), mid));
                    !cuts.iter().any(|x| (0..3).all(|a| w[a] >= x[a].min(x[a + 3]) && w[a] <= x[a].max(x[a + 3])))
                });
            }
            let after: usize = m.bones.iter().map(|b| b.cubes.len()).sum();
            log.push(format!("{}: {} -> {} Würfel (Schnittboxen)", part.name, before, after));
        }
        // bone names
        let mut ren: HashMap<String, String> = HashMap::new();
        for b in &m.bones {
            let target = match out.bone(&b.name) {
                None => b.name.clone(),
                Some(ex) if same(ex.pivot, b.pivot) && same(ex.rotation, b.rotation) => b.name.clone(),
                Some(_) => {
                    let mut n = format!("{}_{}", part.name, b.name);
                    let mut i = 2;
                    while out.bone(&n).is_some() {
                        n = format!("{}_{}{i}", part.name, b.name);
                        i += 1;
                    }
                    n
                }
            };
            ren.insert(b.name.clone(), target);
        }
        let mut cubes_in = 0;
        for b in &m.bones {
            let target = ren[&b.name].clone();
            let mut cubes = b.cubes.clone();
            for c in cubes.iter_mut() {
                c.uv = match &c.uv {
                    Uv::Box([u, v]) => Uv::Box([*u, *v + voff as f64]),
                    Uv::PerFace(list) => {
                        let mut l = list.clone();
                        for fu in l.iter_mut() {
                            fu.uv[1] += voff as f64;
                        }
                        Uv::PerFace(l)
                    }
                    Uv::SharedWith(bb, cc) => Uv::SharedWith(ren.get(bb).cloned().unwrap_or(bb.clone()), cc.clone()),
                    Uv::Auto => Uv::Auto,
                };
                // cube names must stay unique within a bone
                if let Some(ex) = out.bone(&target) {
                    if ex.cubes.iter().any(|x| x.name == c.name) {
                        c.name = format!("{}_{}", part.name, c.name);
                    }
                }
            }
            cubes_in += cubes.len();
            match out.bones.iter_mut().find(|x| x.name == target) {
                Some(ex) => {
                    ex.cubes.extend(cubes);
                    ex.locators.extend(b.locators.clone());
                }
                None => {
                    let mut nb = b.clone();
                    nb.name = target.clone();
                    nb.parent = b.parent.as_ref().map(|p| ren.get(p).cloned().unwrap_or(p.clone()));
                    nb.cubes = cubes;
                    out.bones.push(nb);
                }
            }
        }
        // animations: same name -> tracks join
        for a in &m.animations {
            let mut a2 = a.clone();
            for t in a2.tracks.iter_mut() {
                t.bone = ren.get(&t.bone).cloned().unwrap_or(t.bone.clone());
            }
            a2.json_key = None;
            match out.animations.iter_mut().find(|x| x.name == a2.name) {
                Some(ex) => {
                    ex.length = ex.length.max(a2.length);
                    for t in a2.tracks {
                        if !ex.tracks.iter().any(|x| x.bone == t.bone && x.channel == t.channel) {
                            ex.tracks.push(t);
                        }
                    }
                    ex.sounds.extend(a2.sounds);
                    ex.events.extend(a2.events);
                }
                None => out.animations.push(a2),
            }
        }
        let tex = upscale(&part.scene.tex, f as u32);
        let h_uv = tex.h.div_ceil(k);
        log.push(format!("{}: {} Würfel, Textur ab v={voff}", part.name, cubes_in));
        stack.push((tex, voff));
        voff += h_uv;
    }
    // parents that do not exist -> top level
    let names: Vec<String> = out.bones.iter().map(|b| b.name.clone()).collect();
    for b in out.bones.iter_mut() {
        if let Some(p) = &b.parent {
            if !names.contains(p) {
                log.push(format!("Warnung: Elternknochen {p} von {} fehlt -> oberste Ebene", b.name));
                b.parent = None;
            }
        }
    }
    // parents before children
    let mut order = Vec::new();
    let mut done = std::collections::HashSet::new();
    fn visit(i: usize, m: &Model, done: &mut std::collections::HashSet<usize>, order: &mut Vec<usize>, depth: usize) {
        if done.contains(&i) || depth > m.bones.len() {
            return;
        }
        if let Some(p) = m.bones[i].parent.as_ref().and_then(|p| m.bone_index(p)) {
            visit(p, m, done, order, depth + 1);
        }
        if done.insert(i) {
            order.push(i);
        }
    }
    for i in 0..out.bones.len() {
        visit(i, &out, &mut done, &mut order, 0);
    }
    out.bones = order.into_iter().map(|i| out.bones[i].clone()).collect();
    out.tex_h = voff.div_ceil(16) * 16;
    let mut tex = Texture::new(out.tex_w * k, out.tex_h * k);
    let mut emit = vec![0u8; (tex.w * tex.h) as usize];
    let mut any = false;
    for (t, v) in &stack {
        let oy = v * k;
        for y in 0..t.h {
            for x in 0..t.w.min(tex.w) {
                tex.set(x as i64, (oy + y) as i64, t.get(x as i64, y as i64));
                if t.glows(x as i64, y as i64) {
                    emit[((oy + y) * tex.w + x) as usize] = 1;
                    any = true;
                }
            }
        }
    }
    if any {
        tex.emit = emit;
    }
    out.look.density = k;
    let cubes: usize = out.bones.iter().map(|b| b.cubes.len()).sum();
    log.push(format!("fertig: {cubes} Würfel, {} Knochen, Textur {}x{}", out.bones.len(), tex.w, tex.h));
    Ok(Merged { scene: Scene { model: out, tex, tex_path: None, notes: Vec::new() }, log })
}
