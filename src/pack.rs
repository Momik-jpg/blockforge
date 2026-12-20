//! Game-ready export (the dragon's `spielfertig.py`, Blockbench "Export GeckoLib Model"):
//! writes geo, animations, texture and glow mask into a mod's resources folder under a mob id,
//! pads the texture to powers of two, renames animation keys to `animation.<id>.<clip>` and checks
//! everything GeckoLib would trip over.

use std::path::PathBuf;

use crate::model::Uv;
use crate::scene::{self, Scene};
use crate::texture::Texture;

pub struct PackOpts {
    pub assets: PathBuf,
    pub modid: String,
    pub id: String,
    pub gl5: bool,
    pub pow2: bool,
}

pub struct PackReport {
    pub written: Vec<PathBuf>,
    pub problems: Vec<String>,
    pub summary: String,
}

pub fn check(s: &Scene) -> Vec<String> {
    let m = &s.model;
    let mut p = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for b in &m.bones {
        if let Some(par) = &b.parent {
            if !seen.contains(par) {
                p.push(format!("Knochen {}: Eltern {par} fehlt oder steht später", b.name));
            }
        }
        seen.insert(b.name.clone());
        for c in &b.cubes {
            if c.size.iter().filter(|v| v.abs() < 1e-9).count() >= 2 {
                p.push(format!("{}.{}: leerer Würfel {:?}", b.name, c.name, c.size));
            }
            if let Uv::PerFace(list) = &c.uv {
                for f in list {
                    let (u0, u1) = (f.uv[0].min(f.uv[0] + f.size[0]), f.uv[0].max(f.uv[0] + f.size[0]));
                    let (v0, v1) = (f.uv[1].min(f.uv[1] + f.size[1]), f.uv[1].max(f.uv[1] + f.size[1]));
                    if u0 < -1e-6 || v0 < -1e-6 || u1 > m.tex_w as f64 + 1e-6 || v1 > m.tex_h as f64 + 1e-6 {
                        p.push(format!("{}.{}: UV {} ausserhalb der Textur", b.name, c.name, f.name));
                    }
                }
            }
            if let Uv::Box([u, v]) = c.uv {
                let (w, h) = c.box_uv_footprint();
                if u < 0.0 || v < 0.0 || u + w as f64 > m.tex_w as f64 + 1e-6 || v + h as f64 > m.tex_h as f64 + 1e-6 {
                    p.push(format!("{}.{}: Box-UV ragt aus der Textur", b.name, c.name));
                }
            }
        }
    }
    for a in &m.animations {
        for t in &a.tracks {
            if m.bone(&t.bone).is_none() {
                p.push(format!("Animation {}: Knochen {} gibt es im Modell nicht", a.name, t.bone));
            }
        }
    }
    p
}

pub fn pack(s: &Scene, o: &PackOpts) -> anyhow::Result<PackReport> {
    let mut sc = Scene { model: s.model.clone(), tex: s.tex.clone(), tex_path: None, notes: Vec::new() };
    sc.model.name = o.id.clone();
    for a in sc.model.animations.iter_mut() {
        a.json_key = None; // -> animation.<id>.<name>
    }
    if o.pow2 {
        let k = (sc.tex.w / sc.model.tex_w.max(1)).max(1);
        let (tw, th) = (sc.tex.w.next_power_of_two(), sc.tex.h.next_power_of_two());
        if (tw, th) != (sc.tex.w, sc.tex.h) {
            let mut t = Texture::new(tw, th);
            let mut emit = if sc.tex.emit.is_empty() { Vec::new() } else { vec![0u8; (tw * th) as usize] };
            for y in 0..sc.tex.h {
                for x in 0..sc.tex.w {
                    t.set(x as i64, y as i64, sc.tex.get(x as i64, y as i64));
                    if !emit.is_empty() && sc.tex.glows(x as i64, y as i64) {
                        emit[(y * tw + x) as usize] = 1;
                    }
                }
            }
            t.emit = emit;
            sc.tex = t;
            sc.model.tex_w = tw / k;
            sc.model.tex_h = th / k;
        }
    }
    let problems = check(&sc);
    let base = o.assets.join("assets").join(&o.modid);
    let (geo_dir, anim_dir) = if o.gl5 {
        (base.join("geckolib").join("models"), base.join("geckolib").join("animations"))
    } else {
        (base.join("geo"), base.join("animations"))
    };
    let tex_dir = base.join("textures").join("entity");
    let mut written = Vec::new();
    for d in [&geo_dir, &anim_dir, &tex_dir] {
        crate::sandbox::create_dir_all(d)?;
    }
    let geo = geo_dir.join(format!("{}.geo.json", o.id));
    crate::sandbox::write(&geo, crate::export::geo::pretty(&crate::export::geo::to_json(&sc.model)))?;
    written.push(geo);
    if !sc.model.animations.is_empty() {
        let a = anim_dir.join(format!("{}.animation.json", o.id));
        crate::sandbox::write(&a, crate::export::geo::pretty(&crate::anim::to_json(&sc.model)))?;
        written.push(a);
    }
    let t = tex_dir.join(format!("{}.png", o.id));
    sc.tex.write_png(&t)?;
    written.push(t);
    let mut glowing = 0;
    if let Some(g) = scene::glow_layer(&sc.tex) {
        glowing = sc.tex.emit.iter().filter(|e| **e > 0).count();
        let gp = tex_dir.join(format!("{}_glowmask.png", o.id));
        g.write_png(&gp)?;
        written.push(gp);
    }
    let cubes: usize = sc.model.bones.iter().map(|b| b.cubes.len()).sum();
    let clips: Vec<String> = sc.model.animations.iter().map(|a| a.key(&o.id)).collect();
    let summary = format!(
        "{}: {} Knochen, {} Würfel, Textur {}x{}, {} leuchtende Texel, Clips {:?}",
        o.id,
        sc.model.bones.len(),
        cubes,
        sc.tex.w,
        sc.tex.h,
        glowing,
        clips
    );
    Ok(PackReport { written, problems, summary })
}
