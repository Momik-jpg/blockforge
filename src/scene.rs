//! A model together with its texture and glow layer, loaded from a `.bf` or a `.geo.json`
//! (animation file and texture are found next to it or in the usual GeckoLib folders).
//! All "toolbox" commands (bake, repack, paint, merge, pack, gltf, compare …) work on a `Scene`
//! and write a `.geo.json` + `.animation.json` + `.png` (+ `_glowmask.png`) again.

use std::path::{Path, PathBuf};

use crate::model::Model;
use crate::texture::{self, Texture};

pub struct Scene {
    pub model: Model,
    /// Always filled: the PNG, or the texture painted from the `.bf` colours.
    pub tex: Texture,
    /// Where the texture came from, if it is a file.
    pub tex_path: Option<PathBuf>,
    pub notes: Vec<String>,
}

fn stem_of(p: &Path) -> String {
    p.file_name()
        .and_then(|f| f.to_str())
        .unwrap_or("")
        .trim_end_matches(".json")
        .trim_end_matches(".geo")
        .trim_end_matches(".bf")
        .to_string()
}

fn first_file(c: Vec<PathBuf>) -> Option<PathBuf> {
    c.into_iter().find(|p| p.is_file())
}

/// Usual places of the animation file of a `.geo.json`.
pub fn find_animation(geo: &Path) -> Option<PathBuf> {
    let dir = geo.parent().unwrap_or(Path::new("."));
    let s = stem_of(geo);
    first_file(vec![
        dir.join(format!("{s}.animation.json")),
        dir.join("..").join("animations").join(format!("{s}.animation.json")),
        dir.join("..").join("..").join("animations").join(format!("{s}.animation.json")),
    ])
}

/// Usual places of the texture of a `.geo.json`.
pub fn find_texture(geo: &Path) -> Option<PathBuf> {
    let dir = geo.parent().unwrap_or(Path::new("."));
    let s = stem_of(geo);
    first_file(vec![
        dir.join(format!("{s}.png")),
        dir.join("..").join("textures").join("entity").join(format!("{s}.png")),
        dir.join("..").join("..").join("textures").join("entity").join(format!("{s}.png")),
    ])
}

/// Marks texels as glowing from a glow layer: any texel with alpha > 0 and some colour, or a
/// grey mask (`glowmask.png` of the dragon pipeline: L > 8).
pub fn apply_glow(tex: &mut Texture, glow: &Texture) {
    if glow.w == 0 || glow.h == 0 {
        return;
    }
    let mut emit = vec![0u8; (tex.w * tex.h) as usize];
    let mut any = false;
    for y in 0..tex.h {
        for x in 0..tex.w {
            let gx = (x as u64 * glow.w as u64 / tex.w as u64) as i64;
            let gy = (y as u64 * glow.h as u64 / tex.h as u64) as i64;
            let g = glow.get(gx, gy);
            if g[3] > 0 && g[0].max(g[1]).max(g[2]) > 8 {
                emit[(y * tex.w + x) as usize] = 1;
                any = true;
            }
        }
    }
    if any {
        tex.emit = emit;
    }
}

/// Glow layer next to a texture: `<stem>_glowmask.png`, `<stem>_glow.png` or `glowmask.png`.
pub fn find_glow(tex_path: &Path) -> Option<PathBuf> {
    let dir = tex_path.parent().unwrap_or(Path::new("."));
    let s = tex_path.file_stem().and_then(|f| f.to_str()).unwrap_or("");
    first_file(vec![
        dir.join(format!("{s}_glowmask.png")),
        dir.join(format!("{s}_glow.png")),
        dir.join("glowmask.png"),
    ])
}

/// Only the model, but with the animations of the file next to a `.geo.json`.
pub fn load_model(path: &Path) -> anyhow::Result<Model> {
    let l = crate::load_any(path)?;
    let mut m = l.model;
    if path.to_string_lossy().ends_with(".json") && l.tex.is_none() {
        if let Some(a) = find_animation(path) {
            crate::import::animations_from_json(&mut m, &serde_json::from_str(&crate::sandbox::read_string(&a)?)?);
        }
    }
    Ok(m)
}

/// Loads a `.bf` or `.geo.json` with animations, texture and glow layer.
pub fn load(path: &Path, tex_override: Option<&Path>, anim_override: Option<&Path>) -> anyhow::Result<Scene> {
    let loaded = crate::load_any(path)?;
    let foreign_tex = loaded.tex;
    let mut notes = loaded.notes;
    let mut model = loaded.model;
    let is_json = path.to_string_lossy().ends_with(".json") && foreign_tex.is_none();
    let dir = path.parent().unwrap_or(Path::new("."));
    if is_json {
        if let Some(a) = anim_override.map(Path::to_path_buf).or_else(|| find_animation(path)) {
            let v: serde_json::Value = serde_json::from_str(&crate::sandbox::read_string(&a)?)?;
            notes.extend(crate::import::animations_from_json(&mut model, &v));
        }
    }
    let tex_path = match tex_override {
        Some(t) => Some(t.to_path_buf()),
        None if is_json => find_texture(path),
        None => model.look.file.as_ref().map(|f| dir.join(f)),
    };
    let mut tex = match (&tex_path, foreign_tex) {
        (Some(p), _) => Texture::load_png(p)?,
        (None, Some(t)) => t,
        (None, None) => texture::generate(&model),
    };
    if let Some(p) = &tex_path {
        if let Some(g) = find_glow(p) {
            if g != *p {
                apply_glow(&mut tex, &Texture::load_png(&g)?);
            }
        }
    }
    Ok(Scene { model, tex, tex_path, notes })
}

/// Writes `<dir>/<name>.geo.json`, `.animation.json` (if any), `.png` and `_glowmask.png` (if anything glows).
pub fn save(s: &Scene, dir: &Path, name: &str) -> anyhow::Result<Vec<PathBuf>> {
    crate::sandbox::create_dir_all(dir)?;
    let mut m = s.model.clone();
    m.name = name.to_string();
    let mut out = Vec::new();
    let geo = dir.join(format!("{name}.geo.json"));
    crate::sandbox::write(&geo, crate::export::geo::pretty(&crate::export::geo::to_json(&m)))?;
    out.push(geo);
    if !m.animations.is_empty() {
        let a = dir.join(format!("{name}.animation.json"));
        crate::sandbox::write(&a, crate::export::geo::pretty(&crate::anim::to_json(&m)))?;
        out.push(a);
    }
    let t = dir.join(format!("{name}.png"));
    s.tex.write_png(&t)?;
    out.push(t);
    if let Some(g) = glow_layer(&s.tex) {
        let gp = dir.join(format!("{name}_glowmask.png"));
        g.write_png(&gp)?;
        out.push(gp);
    }
    Ok(out)
}

/// Glowing texels in their colour, everything else transparent (GeckoLib AutoGlowingGeoLayer / UMR).
pub fn glow_layer(t: &Texture) -> Option<Texture> {
    if t.emit.iter().all(|e| *e == 0) {
        return None;
    }
    let mut g = Texture::new(t.w, t.h);
    for (i, e) in t.emit.iter().enumerate() {
        if *e > 0 {
            g.rgba[i * 4..i * 4 + 3].copy_from_slice(&t.rgba[i * 4..i * 4 + 3]);
            g.rgba[i * 4 + 3] = 255;
        }
    }
    Some(g)
}

/// Texture pixels per UV unit of this scene (the PNG may be an integer multiple of the UV size).
pub fn texel_scale(s: &Scene) -> (f64, f64) {
    (s.tex.w as f64 / s.model.tex_w.max(1) as f64, s.tex.h as f64 / s.model.tex_h.max(1) as f64)
}
