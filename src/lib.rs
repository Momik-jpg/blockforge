//! blockforge – headless modeler for Minecraft GeckoLib models.

pub mod addon;
pub mod anim;
pub mod animtools;
pub mod bake;
pub mod bau;
pub mod blocks;
pub mod build;
pub mod foreign;
pub mod edit;
pub mod expand;
pub mod nbt;
pub mod noise;
pub mod plan;
pub mod plancheck;
pub mod planview;
pub mod terrain;
pub mod gait;
pub mod geom;
pub mod sandbox;
pub mod scene;
pub mod spec;
pub mod studio;
pub mod collide;
pub mod compare;
pub mod import;
pub mod export {
    pub mod bbmodel;
    pub mod geo;
    pub mod gltf;
}
pub mod layout;
pub mod material;
pub mod mcp;
pub mod merge;
pub mod mesh;
pub mod pack;
pub mod model;
pub mod modeltools;
pub mod parse;
pub mod relief;
pub mod render;
pub mod repack;
pub mod templates;
pub mod texture;
pub mod uv;
pub mod validate;
pub mod voxel;
pub mod web;

use model::Model;

/// " Meintest du «x»?" for the closest candidate within a few typos, else "".
/// Helps people and AI assistants fix a misspelt bone, cube or command name at once.
pub fn did_you_mean<'a>(word: &str, candidates: impl IntoIterator<Item = &'a str>) -> String {
    fn dist(a: &str, b: &str) -> usize {
        let (a, b): (Vec<char>, Vec<char>) = (a.to_lowercase().chars().collect(), b.to_lowercase().chars().collect());
        // edit distance where swapping two neighbouring letters counts as one typo
        let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
        for (i, row) in d.iter_mut().enumerate() {
            row[0] = i;
        }
        for j in 0..=b.len() {
            d[0][j] = j;
        }
        for i in 1..=a.len() {
            for j in 1..=b.len() {
                let cost = usize::from(a[i - 1] != b[j - 1]);
                d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + cost);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    d[i][j] = d[i][j].min(d[i - 2][j - 2] + 1);
                }
            }
        }
        d[a.len()][b.len()]
    }
    let limit = (word.chars().count() / 3).max(1);
    candidates
        .into_iter()
        .filter(|c| *c != word)
        .map(|c| (dist(word, c), c))
        .filter(|(d, _)| *d <= limit)
        .min_by_key(|(d, _)| *d)
        .map(|(_, c)| format!(" Meintest du «{c}»?"))
        .unwrap_or_default()
}

/// `.bf` source -> finished model with UVs assigned.
pub fn compile(src: &str) -> anyhow::Result<Model> {
    let lines = parse::parse(src)?;
    let mut m = layout::build(&lines)?;
    uv::assign(&mut m).map_err(anyhow::Error::msg)?;
    Ok(m)
}

/// Loads a `.bf`, `.geo.json`, Blockbench `.bbmodel` or Java block/item `.json` into a model.
pub fn load(path: &std::path::Path) -> anyhow::Result<Model> {
    Ok(load_any(path)?.model)
}

/// Like `load`, plus the embedded texture (`.bbmodel`, Java models) and notes about anything
/// that was simplified.
pub fn load_any(path: &std::path::Path) -> anyhow::Result<foreign::Loaded> {
    let text = sandbox::read_string(path)?;
    match foreign::kind(path, &text) {
        foreign::Kind::Bf => Ok(foreign::Loaded { model: compile(&text)?, tex: None, notes: Vec::new() }),
        foreign::Kind::Geo => {
            let v: serde_json::Value = serde_json::from_str(&text)?;
            Ok(foreign::Loaded { model: export::geo::from_json(&v).map_err(anyhow::Error::msg)?, tex: None, notes: Vec::new() })
        }
        foreign::Kind::BbModel => {
            let v: serde_json::Value = serde_json::from_str(&text)?;
            foreign::from_bbmodel(&v)
        }
        foreign::Kind::Java => foreign::from_java(path),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn did_you_mean_finds_typos() {
        assert_eq!(super::did_you_mean("haed", ["head", "body"]), " Meintest du «head»?");
        assert_eq!(super::did_you_mean("abvoe", ["above", "below"]), " Meintest du «above»?");
        assert_eq!(super::did_you_mean("tail", ["head", "body"]), "");
    }
}
