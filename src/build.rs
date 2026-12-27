//! Writing all output files for a model (geo, animation, texture). Shared by CLI and MCP server.

use std::path::{Path, PathBuf};

use crate::model::Model;
use crate::{anim, export::geo, texture};

#[derive(Clone, Debug, Default)]
pub struct BuildOpts {
    /// Exact path of the .geo.json; animation and texture go next to it.
    pub out: Option<PathBuf>,
    /// Mod resources folder (e.g. src/main/resources); needs `modid`.
    pub assets: Option<PathBuf>,
    pub modid: Option<String>,
    /// GeckoLib 5 folder layout instead of GeckoLib 4.
    pub gl5: bool,
}

pub struct Outputs {
    pub geo: PathBuf,
    pub animation: Option<PathBuf>,
    pub texture: Option<PathBuf>,
}

/// Where the files would go, without writing anything.
pub fn plan(m: &Model, input: &Path, o: &BuildOpts) -> Outputs {
    let file = |dir: &Path, ext: &str| dir.join(format!("{}{ext}", m.name));
    let (geo_p, anim_dir, tex_dir) = match (&o.out, &o.assets, &o.modid) {
        (Some(out), _, _) => {
            let dir = out.parent().unwrap_or(Path::new(".")).to_path_buf();
            (out.clone(), dir.clone(), dir)
        }
        (None, Some(a), Some(id)) => {
            let base = a.join("assets").join(id);
            let (g, an) = if o.gl5 {
                (base.join("geckolib").join("models"), base.join("geckolib").join("animations"))
            } else {
                (base.join("geo"), base.join("animations"))
            };
            (file(&g, ".geo.json"), an, base.join("textures").join("entity"))
        }
        _ => {
            let dir = input.parent().unwrap_or(Path::new(".")).to_path_buf();
            (file(&dir, ".geo.json"), dir.clone(), dir)
        }
    };
    Outputs {
        geo: geo_p,
        animation: (!m.animations.is_empty()).then(|| file(&anim_dir, ".animation.json")),
        // a `texture … file …` PNG belongs to the user and is never overwritten
        texture: m.look.file.is_none().then(|| file(&tex_dir, ".png")),
    }
}

fn mkdirs(p: &Path) -> anyhow::Result<()> {
    if let Some(d) = p.parent() {
        if !d.as_os_str().is_empty() {
            crate::sandbox::create_dir_all(d)?;
        }
    }
    Ok(())
}

/// Writes geo, animation and generated texture. Returns the written paths.
pub fn write_all(m: &Model, input: &Path, o: &BuildOpts) -> anyhow::Result<Vec<PathBuf>> {
    let out = plan(m, input, o);
    let mut written = Vec::new();
    mkdirs(&out.geo)?;
    crate::sandbox::write(&out.geo, geo::pretty(&geo::to_json(m)))?;
    written.push(out.geo);
    if let Some(p) = out.animation {
        mkdirs(&p)?;
        crate::sandbox::write(&p, geo::pretty(&anim::to_json(m)))?;
        written.push(p);
    }
    if let Some(p) = out.texture {
        mkdirs(&p)?;
        texture::generate(m).write_png(&p)?;
        // GeckoLib/UMR pick up <id>_glowmask.png automatically when it exists
        if let Some(g) = texture::glowmask(m) {
            let gp = p.with_file_name(format!("{}_glowmask.png", m.name));
            g.write_png(&gp)?;
            written.push(p);
            written.push(gp);
        } else {
            written.push(p);
        }
    }
    Ok(written)
}
