//! Add-ons: folders with data for one project (rules, palettes, materials, building parts,
//! templates, recipes). Data only: an add-on can never run foreign code, its recipes consist of
//! blockforge commands.
//!
//! ```text
//! addons/<name>/addon.json     description, profiles, palettes, materials, recipes
//! addons/<name>/parts/*.bf|.bau        `include <name>/<part>` in .bf and .bau
//! addons/<name>/templates/*.bf|.bau    `blockforge new <name>/<template> <new name>`
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use anyhow::{anyhow, bail, ensure, Context, Result};
use serde_json::Value;

use crate::modeltools::matches;
use crate::model::Model;
use crate::texture::Texture;
use crate::validate::{Diag, Level};

/// Shipped inside the program: (name, addon.json, files as (folder, name, text)).
type BuiltIn = (&'static str, &'static str, &'static [(&'static str, &'static str, &'static str)]);
const BUILT_IN: &[BuiltIn] = &[
    ("minecraft", include_str!("../addons/minecraft/addon.json"), &[("parts", "bauteile.bau", include_str!("../addons/minecraft/parts/bauteile.bau"))]),
    ("umr", include_str!("../addons/umr/addon.json"), &[]),
];

/// Folders searched for add-ons, separated like PATH.
pub const ENV: &str = "BLOCKFORGE_ADDONS";

#[derive(Clone, Debug, Default)]
pub struct Addon {
    pub name: String,
    pub dir: PathBuf,
    pub about: String,
    pub version: String,
    pub author: String,
    pub license: String,
    pub palettes: BTreeMap<String, Vec<[u8; 3]>>,
    pub materials: BTreeMap<String, Vec<String>>,
    pub profiles: BTreeMap<String, Profile>,
    pub recipes: BTreeMap<String, Recipe>,
}

/// Rules of a style guide. Everything is optional.
#[derive(Clone, Debug, Default)]
pub struct Profile {
    pub min_bones_per_cube: Option<f64>,
    pub min_cube: Option<f64>,
    pub max_cubes: Option<f64>,
    pub max_bones: Option<f64>,
    pub texture_max: Option<f64>,
    pub texture_min: Option<f64>,
    pub power_of_two: bool,
    pub contrast_min: Option<f64>,
    pub contrast_max: Option<f64>,
    /// share of lonely bright or dark texels in percent
    pub confetti_max: Option<f64>,
    pub max_colors: Option<f64>,
    pub slits: bool,
    /// clips and bones that must exist (`*` allowed)
    pub clips: Vec<String>,
    pub bones: Vec<String>,
    /// largest thickness of the thinnest side of the whole model (flat swords)
    pub max_thickness: Option<f64>,
    /// eyes: how far a bone named like this may stick out of its parent
    pub eyes_flush: Option<f64>,
}

#[derive(Clone, Debug, Default)]
pub struct Recipe {
    pub about: String,
    /// parameter and default (`None` = must be given)
    pub params: Vec<(String, Option<String>)>,
    pub steps: Vec<String>,
}

fn strings(v: &Value, what: &str) -> Result<Vec<String>> {
    v.as_array().ok_or_else(|| anyhow!("{what}: erwartet eine Liste"))?.iter().map(|s| s.as_str().map(String::from).ok_or_else(|| anyhow!("{what}: erwartet Texte"))).collect()
}

impl Profile {
    pub fn from_json(v: &Value) -> Result<Profile> {
        let mut p = Profile::default();
        for (k, v) in v.as_object().ok_or_else(|| anyhow!("Profil: erwartet ein Objekt"))? {
            let num = || v.as_f64().filter(|x| x.is_finite() && *x >= 0.0).map(Some).ok_or_else(|| anyhow!("{k}: erwartet eine Zahl ab 0"));
            let yes = || v.as_bool().ok_or_else(|| anyhow!("{k}: erwartet true oder false"));
            match k.as_str() {
                "min_bones_per_cube" => p.min_bones_per_cube = num()?,
                "min_cube" => p.min_cube = num()?,
                "max_cubes" => p.max_cubes = num()?,
                "max_bones" => p.max_bones = num()?,
                "texture_max" => p.texture_max = num()?,
                "texture_min" => p.texture_min = num()?,
                "contrast_min" => p.contrast_min = num()?,
                "contrast_max" => p.contrast_max = num()?,
                "confetti_max" => p.confetti_max = num()?,
                "max_colors" => p.max_colors = num()?,
                "max_thickness" => p.max_thickness = num()?,
                "eyes_flush" => p.eyes_flush = num()?,
                "power_of_two" => p.power_of_two = yes()?,
                "slits" => p.slits = yes()?,
                "clips" => p.clips = strings(v, k)?,
                "bones" => p.bones = strings(v, k)?,
                "about" => {}
                _ => bail!("Regel «{k}» gibt es nicht. Erlaubt: min_bones_per_cube min_cube max_cubes max_bones texture_max texture_min power_of_two contrast_min contrast_max confetti_max max_colors slits clips bones max_thickness eyes_flush"),
            }
        }
        Ok(p)
    }

    /// `tex` = the real texture; without one the colour rules are skipped.
    pub fn check(&self, m: &Model, tex: Option<&Texture>) -> Vec<Diag> {
        let mut d = Vec::new();
        let mut warn = |code: &'static str, msg: String| d.push(Diag { level: Level::Warn, line: None, code, msg });
        let cubes: usize = m.bones.iter().map(|b| b.cubes.len()).sum();
        let bones = m.bones.len();
        if self.min_bones_per_cube.is_some_and(|k| (bones as f64) < k * cubes as f64) {
            warn("stil-rig", format!("{bones} Bones für {cubes} Würfel sind zu wenig, um das Modell gut zu bewegen"));
        }
        if let Some(k) = self.max_cubes.filter(|k| cubes as f64 > *k) {
            warn("stil-wuerfel", format!("{cubes} Würfel, erlaubt sind {k}: lieber wenige grosse Blöcke"));
        }
        if let Some(k) = self.max_bones.filter(|k| bones as f64 > *k) {
            warn("stil-bones", format!("{bones} Bones, erlaubt sind {k}"));
        }
        if let Some(k) = self.min_cube {
            let tiny: Vec<String> = m.bones.iter().flat_map(|b| b.cubes.iter().map(move |c| (b, c))).filter(|(_, c)| c.size.iter().any(|s| *s > 0.0 && *s < k)).map(|(b, c)| format!("{}.{}", b.name, c.name)).collect();
            if !tiny.is_empty() {
                warn("stil-klein", format!("{} Würfel dünner als {k} px, z. B. {}", tiny.len(), tiny.iter().take(4).cloned().collect::<Vec<_>>().join(", ")));
            }
        }
        for c in self.clips.iter().filter(|c| !m.animations.iter().any(|a| matches(c, &a.name))) {
            warn("stil-clip", format!("Animation «{c}» fehlt"));
        }
        for b in self.bones.iter().filter(|c| !m.bones.iter().any(|a| matches(c, &a.name))) {
            warn("stil-bone", format!("Bone «{b}» fehlt"));
        }
        if let Some(k) = self.max_thickness {
            let (lo, hi) = crate::geom::bounds(m, &crate::render::Pose::new());
            let t = (0..3).map(|i| hi[i] - lo[i]).fold(f64::MAX, f64::min);
            if t > k {
                warn("stil-dicke", format!("das Modell ist {t:.1} px dick, erlaubt sind {k}"));
            }
        }
        if let Some(k) = self.eyes_flush {
            let mats = crate::render::bone_matrices(m, &crate::render::Pose::new());
            let front = |i: usize| (0..m.bones[i].cubes.len()).flat_map(|c| crate::render::cube_corners(m, &mats, i, c)).map(|p| p[2]).fold(f64::MAX, f64::min);
            for (i, b) in m.bones.iter().enumerate() {
                let n = b.name.to_lowercase();
                if !(n.contains("eye") || n.contains("auge")) || b.cubes.is_empty() {
                    continue;
                }
                // nearest ancestor that has cubes
                let head = m.ancestors(&b.name).iter().filter_map(|a| m.bone_index(a)).find(|a| !m.bones[*a].cubes.is_empty());
                if let Some(out) = head.map(|h| front(h) - front(i)).filter(|o| *o > k + 1e-6) {
                    warn("stil-auge", format!("Auge «{}» steht {out:.1} px aus dem Kopf heraus, erlaubt sind {k}", b.name));
                }
            }
        }
        if self.slits {
            d.extend(crate::modeltools::slits(m));
        }
        let mut warn = |code: &'static str, msg: String| d.push(Diag { level: Level::Warn, line: None, code, msg });
        let (w, h) = (m.tex_w, m.tex_h);
        if (self.power_of_two && !(w.is_power_of_two() && h.is_power_of_two())) || self.texture_max.is_some_and(|k| w.max(h) as f64 > k) || self.texture_min.is_some_and(|k| (w.max(h) as f64) < k) {
            warn("stil-textur", format!("Texturgrösse {w}x{h} passt nicht zu den Regeln{}", self.texture_max.map_or(String::new(), |k| format!(" (höchstens {k})"))));
        }
        let Some(t) = tex else { return d };
        if let Some(c) = crate::validate::umr::contrast(t) {
            if let Some(k) = self.contrast_min.filter(|k| c < *k) {
                warn("stil-kontrast", format!("Helligkeitsspanne {c:.0}, verlangt sind mindestens {k}"));
            }
            if let Some(k) = self.contrast_max.filter(|k| c > *k) {
                warn("stil-kontrast", format!("Helligkeitsspanne {c:.0}, erlaubt sind höchstens {k}: die Textur wirkt unruhig"));
            }
        }
        if let Some(k) = self.confetti_max {
            let c = crate::modeltools::confetti(m, t) * 100.0;
            if c > k {
                warn("stil-unruhe", format!("{c:.1} % der Bildpunkte sind einzelne helle oder dunkle Tupfer, erlaubt sind {k} %. Abhilfe: blockforge tex --colors 24 oder weniger Rauschen"));
            }
        }
        if let Some(k) = self.max_colors {
            let n = crate::modeltools::palette(t).len();
            if n as f64 > k {
                warn("stil-farben", format!("{n} Farben, erlaubt sind {k}: blockforge tex --colors {k}"));
            }
        }
        d
    }
}

pub fn load(dir: &Path) -> Result<Addon> {
    let file = dir.join("addon.json");
    parse(dir, &crate::sandbox::read_string(&file)?)
}

fn parse(dir: &Path, text: &str) -> Result<Addon> {
    let file = dir.join("addon.json");
    let v: Value = serde_json::from_str(text).with_context(|| file.display().to_string())?;
    let s = |k: &str| v.get(k).and_then(|x| x.as_str()).unwrap_or("").to_string();
    let name = match s("name") {
        n if n.is_empty() => dir.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        n => n,
    };
    ensure!(!name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_'), "Add-on-Name «{name}»: nur Buchstaben, Ziffern, - und _");
    let mut a = Addon { name, dir: dir.to_path_buf(), about: s("about"), version: s("version"), author: s("author"), license: s("license"), ..Default::default() };
    let each = |k: &str| v.get(k).and_then(|x| x.as_object()).cloned().unwrap_or_default();
    let what = |k: &str, n: &str| format!("{}: {k}.{n}", file.display());
    for (n, x) in each("palettes") {
        let c = strings(&x, &n)?.iter().map(|c| crate::modeltools::hex(c)).collect::<Result<Vec<_>>>().with_context(|| what("palettes", &n))?;
        ensure!(!c.is_empty(), "{}: leer", what("palettes", &n));
        a.palettes.insert(n, c);
    }
    for (n, x) in each("materials") {
        a.materials.insert(n.clone(), strings(&x, &n).with_context(|| what("materials", &n))?);
    }
    for (n, x) in each("profiles") {
        a.profiles.insert(n.clone(), Profile::from_json(&x).with_context(|| what("profiles", &n))?);
    }
    for (n, x) in each("recipes") {
        let steps = strings(&x["steps"], "steps").with_context(|| what("recipes", &n))?;
        let params = x.get("params").and_then(|p| p.as_object()).map(|p| p.iter().map(|(k, v)| (k.clone(), v.as_str().map(String::from).or_else(|| (!v.is_null()).then(|| v.to_string())))).collect()).unwrap_or_default();
        a.recipes.insert(n, Recipe { about: x["about"].as_str().unwrap_or("").into(), params, steps });
    }
    for k in v.as_object().into_iter().flat_map(|o| o.keys()) {
        ensure!(["name", "about", "version", "author", "license", "palettes", "materials", "profiles", "recipes", "requires"].contains(&k.as_str()), "{}: Feld «{k}» gibt es nicht", file.display());
    }
    Ok(a)
}

/// Folders that may hold add-ons: `BLOCKFORGE_ADDONS`, then `addons/` in this or a parent folder.
pub fn folders() -> Vec<PathBuf> {
    let mut v: Vec<PathBuf> = std::env::var_os(ENV).map(|e| std::env::split_paths(&e).collect()).unwrap_or_default();
    if let Ok(cwd) = std::env::current_dir() {
        v.extend(cwd.ancestors().take(6).map(|a| a.join("addons")));
    }
    v.retain(|p| !p.as_os_str().is_empty() && crate::sandbox::check(p).is_ok() && p.is_dir());
    v
}

/// All add-ons; broken ones are reported in the second list. The first of two equal names wins.
pub fn all() -> (Vec<Addon>, Vec<String>) {
    let (mut v, mut bad): (Vec<Addon>, Vec<String>) = (vec![], vec![]);
    for f in folders() {
        let mut dirs: Vec<PathBuf> = std::fs::read_dir(&f).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.join("addon.json").is_file()).collect();
        dirs.sort();
        // BLOCKFORGE_ADDONS may also name an add-on itself
        if f.join("addon.json").is_file() {
            dirs.insert(0, f);
        }
        for d in dirs {
            match load(&d) {
                Ok(a) if v.iter().all(|o| o.name != a.name) => v.push(a),
                Ok(_) => {}
                Err(e) => bad.push(format!("{e:#}")),
            }
        }
    }
    // own folders come first, so a project may replace a built-in add-on
    for (n, text, _) in BUILT_IN {
        if v.iter().all(|o| o.name != *n) && let Ok(a) = parse(Path::new("(eingebaut)"), text) {
            v.push(a);
        }
    }
    (v, bad)
}

fn built_in(a: &Addon) -> &'static [(&'static str, &'static str, &'static str)] {
    if a.dir != Path::new("(eingebaut)") { return &[] }
    BUILT_IN.iter().find(|b| b.0 == a.name).map_or(&[], |b| b.2)
}

/// `addon/thing` or only `thing` when just one add-on has it.
pub fn find<T: Clone>(what: &str, name: &str, get: impl Fn(&Addon) -> &BTreeMap<String, T>) -> Result<(Addon, T)> {
    let (list, bad) = all();
    let (ad, thing) = match name.split_once('/') {
        Some((a, t)) => (Some(a), t),
        None => (None, name),
    };
    let hits: Vec<(Addon, T)> = list.iter().filter(|a| ad.is_none_or(|n| n == a.name)).filter_map(|a| get(a).get(thing).map(|t| (a.clone(), t.clone()))).collect();
    match hits.len() {
        1 => Ok(hits.into_iter().next().unwrap()),
        0 => {
            let there: Vec<String> = list.iter().flat_map(|a| get(a).keys().map(|k| format!("{}/{k}", a.name)).collect::<Vec<_>>()).collect();
            let hint = if there.is_empty() { "kein Add-on gefunden; Ordner addons/ neben dem Projekt oder Umgebungsvariable BLOCKFORGE_ADDONS".to_string() } else { format!("vorhanden: {}", there.join(", ")) };
            bail!("{what} «{name}» gibt es nicht ({hint}){}", bad.first().map_or(String::new(), |b| format!(". Fehlerhaftes Add-on: {b}")))
        }
        _ => bail!("{what} «{name}» gibt es mehrfach: {}", hits.iter().map(|h| format!("{}/{thing}", h.0.name)).collect::<Vec<_>>().join(", ")),
    }
}

fn plain(n: &str) -> bool {
    !n.is_empty() && !n.contains("..") && n.chars().all(|c| c.is_alphanumeric() || "-_./".contains(c)) && !n.starts_with('/')
}

/// Text of `parts/<name>` or `templates/<name>`; `.bf` and `.bau` are tried when no ending is given.
pub fn file(sub: &str, name: &str) -> Result<(PathBuf, String)> {
    ensure!(plain(name), "«{name}»: nur Buchstaben, Ziffern, - _ . und /");
    let (list, _) = all();
    let (ad, thing) = name.split_once('/').unwrap_or(("", name));
    for a in list.iter().filter(|a| ad.is_empty() || a.name == ad) {
        for t in [thing.to_string(), format!("{thing}.bf"), format!("{thing}.bau")] {
            if let Some(f) = built_in(a).iter().find(|f| f.0 == sub && f.1 == t) {
                return Ok((PathBuf::from(f.1), f.2.to_string()));
            }
            let p = a.dir.join(sub).join(&t);
            if p.is_file() {
                return Ok((p.clone(), crate::sandbox::read_string(&p)?));
            }
        }
    }
    let there: Vec<String> = list.iter().flat_map(|a| files(a, sub).into_iter().map(|f| format!("{}/{f}", a.name)).collect::<Vec<_>>()).collect();
    bail!("«{name}» gibt es in keinem Add-on{}", if there.is_empty() { " (keines gefunden: Ordner addons/ oder BLOCKFORGE_ADDONS)".into() } else { format!("; vorhanden: {}", there.join(", ")) })
}

pub fn files(a: &Addon, sub: &str) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(a.dir.join(sub)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "bf" || e == "bau")).filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).collect();
    v.extend(built_in(a).iter().filter(|f| f.0 == sub).map(|f| f.1.to_string()));
    v.sort();
    v
}

/// Splits a command line: spaces separate, quotes keep together, `#` at a word start is a comment
/// unless it looks like a colour.
pub fn words(line: &str) -> Result<Vec<String>> {
    let (mut out, mut cur, mut quote, mut open) = (Vec::new(), String::new(), None, false);
    let c: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < c.len() {
        match (quote, c[i]) {
            (Some(q), x) if x == q => quote = None,
            (Some(_), x) => cur.push(x),
            (None, x @ ('"' | '\'')) => (quote, open) = (Some(x), true),
            (None, '#') if cur.is_empty() && !open && c.get(i + 1).is_none_or(|n| n.is_whitespace()) => break,
            (None, x) if x.is_whitespace() => {
                if !cur.is_empty() || open {
                    out.push(std::mem::take(&mut cur));
                    open = false;
                }
            }
            (None, x) => cur.push(x),
        }
        i += 1;
    }
    ensure!(quote.is_none(), "Anführungszeichen nicht geschlossen: {line}");
    if !cur.is_empty() || open {
        out.push(cur);
    }
    Ok(out)
}

impl Recipe {
    /// Command lines with `{param}` filled in. Values never split into several arguments.
    pub fn lines(&self, given: &[(String, String)]) -> Result<Vec<Vec<String>>> {
        let mut vals: BTreeMap<String, String> = self.params.iter().filter_map(|(k, d)| Some((k.clone(), d.clone()?))).collect();
        for (k, v) in given {
            ensure!(self.params.iter().any(|p| p.0 == *k), "Angabe «{k}» kennt das Rezept nicht (möglich: {})", self.params.iter().map(|p| p.0.as_str()).collect::<Vec<_>>().join(", "));
            vals.insert(k.clone(), v.clone());
        }
        if let Some((k, _)) = self.params.iter().find(|p| !vals.contains_key(&p.0)) {
            bail!("Angabe fehlt: {k}=…");
        }
        // defaults may use other parameters: name = "{in}"
        self.steps
            .iter()
            .map(|s| {
                Ok(words(s)?
                    .into_iter()
                    .map(|mut w| {
                        for _ in 0..3 {
                            for (k, v) in &vals {
                                w = w.replace(&format!("{{{k}}}"), v);
                            }
                        }
                        w
                    })
                    .collect())
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_and_recipes() {
        assert_eq!(words("tex a.bf --tint \"#aa bb\" # Kommentar").unwrap(), ["tex", "a.bf", "--tint", "#aa bb"]);
        assert_eq!(words("tex a.bf --tint #aabbcc").unwrap().len(), 4);
        assert!(words("a \"b").is_err());
        let r = Recipe { about: String::new(), params: vec![("in".into(), None), ("out".into(), Some("{in}.png".into()))], steps: vec!["render {in} -o {out}".into()] };
        assert!(r.lines(&[]).is_err());
        assert_eq!(r.lines(&[("in".into(), "a b --x".into())]).unwrap()[0], ["render", "a b --x", "-o", "a b --x.png"]);
        assert!(r.lines(&[("in".into(), "a".into()), ("quatsch".into(), "1".into())]).is_err());
    }

    #[test]
    fn built_in_parts_build() {
        let p = crate::bau::compile("plan t size 24 12 24 ground 1\nbox 0 -1 0 23 -1 23 stone\ninclude minecraft/bauteile\nuse laterne 3 0 3\nuse brunnen 10 0 10\nuse saeule 16 0 4 5\nuse bogen 17 0 17 3 4", Path::new(".")).unwrap();
        let d = crate::plancheck::check(&p, &Default::default());
        assert!(d.is_empty(), "{d:?}");
        let e = crate::bau::compile("plan t size 4 4 4\ninclude minecraft/nix", Path::new(".")).unwrap_err().to_string();
        assert!(e.contains("Zeile 2") && e.contains("minecraft/bauteile.bau"), "{e}");
    }

    #[test]
    fn profile_rules() {
        let p = Profile::from_json(&serde_json::json!({"max_cubes": 1, "clips": ["walk"], "slits": true, "eyes_flush": 0.3})).unwrap();
        let m = crate::compile("model t\nbone head\ncube h size 8 8 8 at 0 0 0\nbone eye_r parent head\ncube e size 2 2 2 from 1 4 -5").unwrap();
        let c: Vec<_> = p.check(&m, None).iter().map(|d| d.code).collect();
        assert!(c.contains(&"stil-wuerfel") && c.contains(&"stil-clip") && c.contains(&"stil-auge") && !c.contains(&"schlitz"), "{c:?}");
        assert!(Profile::from_json(&serde_json::json!({"quatsch": 1})).is_err());
    }

    #[test]
    fn shipped_addons_are_valid() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("addons");
        for e in std::fs::read_dir(dir).unwrap().flatten() {
            let a = load(&e.path()).unwrap();
            assert!(!a.about.is_empty() && !a.license.is_empty(), "{}", a.name);
        }
    }
}
