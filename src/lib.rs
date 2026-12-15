//! blockforge – headless modeler for Minecraft GeckoLib models.

pub mod anim;
pub mod build;
pub mod collide;
pub mod import;
pub mod export {
    pub mod bbmodel;
    pub mod geo;
}
pub mod layout;
pub mod mcp;
pub mod model;
pub mod parse;
pub mod render;
pub mod templates;
pub mod texture;
pub mod uv;
pub mod validate;
pub mod web;

use model::Model;

/// `.bf` source -> finished model with UVs assigned.
pub fn compile(src: &str) -> anyhow::Result<Model> {
    let lines = parse::parse(src)?;
    let mut m = layout::build(&lines)?;
    uv::assign(&mut m).map_err(anyhow::Error::msg)?;
    Ok(m)
}

/// Loads a `.bf` or `.geo.json` file into a model.
pub fn load(path: &std::path::Path) -> anyhow::Result<Model> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("{} kann nicht gelesen werden: {e}", path.display()))?;
    if path.to_string_lossy().ends_with(".json") {
        let v: serde_json::Value = serde_json::from_str(&text)?;
        export::geo::from_json(&v).map_err(anyhow::Error::msg)
    } else {
        compile(&text)
    }
}
