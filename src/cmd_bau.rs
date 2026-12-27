//! `blockforge bau …` and `blockforge terrain …`

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{anyhow, bail, ensure, Result};
use blockforge::plan::{self, Plan};
use blockforge::{plancheck, planview, sandbox, terrain, validate, voxel};

/// How the picture is taken; shared by `bau render` and `terrain`.
#[derive(clap::Args, Clone)]
pub struct ViewArgs {
    /// north south east west ne nw se sw top oder yaw,pitch; mehrere = Blatt (Standard: se nw south top)
    #[arg(long, allow_hyphen_values = true)]
    view: Vec<String>,
    /// Bildgrösse je Ansicht, BxH
    #[arg(long, default_value = "640x480")]
    size: String,
    /// Kantenglättung 1..4
    #[arg(long, default_value_t = 2)]
    aa: u32,
    #[arg(long, default_value_t = 1.0)]
    zoom: f64,
    /// Bildmitte x,y,z (Plan-Koordinaten)
    #[arg(long, allow_hyphen_values = true)]
    center: Option<String>,
    /// Nacht: nur Lampen und etwas Mond
    #[arg(long)]
    night: bool,
    /// Alles ausserhalb weglassen, zum Hineinsehen: z. B. "y<5", "z>=10", "x<8" (mehrfach)
    #[arg(long)]
    keep: Vec<String>,
    /// Ordner mit echten Blocktexturen (Mod-Ressourcen oder entpackte assets), mehrfach
    #[arg(long)]
    assets: Vec<PathBuf>,
}

#[derive(clap::Subcommand)]
pub enum BauCmd {
    /// .bau übersetzen oder Formate umwandeln; Ziel nach Endung: .nbt .schem .json .json.gz
    Build {
        input: PathBuf,
        /// Zieldatei (mehrfach); Standard: <name>.nbt neben der Eingabe
        #[arg(short, long)]
        out: Vec<PathBuf>,
    },
    /// Schwebende Teile, lose Lampen, halbe Türen, Räume ohne Eingang, kahle Wände, dunkle Böden
    Check {
        input: PathBuf,
        /// auch unbeleuchtete Innenböden melden
        #[arg(long)]
        light: bool,
        #[arg(long)]
        json: bool,
        /// Ordner mit Mod-Texturen; meldet Blöcke ohne Textur
        #[arg(long)]
        assets: Vec<PathBuf>,
    },
    /// Bild ohne Spiel, mit Sonne, Schatten, Glas und Wasser
    Render {
        input: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[command(flatten)]
        v: ViewArgs,
    },
    /// Schnitt als Text: y=3 (Grundriss), x=10 oder z=4 (Aufriss); mehrere mit Komma
    Cut { input: PathBuf, at: String },
    /// Grösse, Blockliste, Marken
    Info {
        input: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// In einen Mod oder ein Datapack: Struktur-.nbt, mit --biomes auch die Weltgenerierung (1.20.1)
    Pack {
        input: PathBuf,
        /// Ordner, der data/ enthält (z. B. src/main/resources oder das Datapack)
        #[arg(long)]
        res: PathBuf,
        #[arg(long)]
        modid: String,
        #[arg(long)]
        id: Option<String>,
        /// Biome oder Biom-Tag, z. B. "#minecraft:is_forest" oder "minecraft:plains,minecraft:meadow"
        #[arg(long)]
        biomes: Option<String>,
        /// mittlerer Abstand in Chunks
        #[arg(long, default_value_t = 32)]
        spacing: u32,
        /// Ordnername structure statt structures (ab Minecraft 1.21)
        #[arg(long)]
        new_folder: bool,
    },
    /// Bauwerk als Modell (.geo.json, Würfel zusammengefasst), z. B. für ein Symbol oder ein Modellhaus
    Model {
        input: PathBuf,
        /// Modellpixel pro Block
        #[arg(long, default_value_t = 1.0)]
        cell: f64,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        assets: Vec<PathBuf>,
    },
}

#[derive(clap::Args)]
pub struct TerrainArgs {
    /// Art der Landschaft
    kind: String,
    /// Breite x Höhe x Tiefe in Blöcken; für Höhenbilder zählt Breite x Tiefe (Unreal z. B. 1009x64x1009)
    #[arg(long, default_value = "128x80x128")]
    size: String,
    #[arg(long, default_value_t = 1, allow_hyphen_values = true)]
    seed: i64,
    /// Zieldatei (mehrfach): .nbt .schem .json(.gz) = Blöcke, .png = 16-Bit-Höhenbild, .r16 = Rohhöhen (Unreal)
    #[arg(short, long)]
    out: Vec<PathBuf>,
    /// zusätzlich ein Bild der Landschaft
    #[arg(long)]
    render: Option<PathBuf>,
    /// weitere Angaben wie in der .bau-Zeile terrain, z. B. --set "sea 20" --set "erosion 2" --set "caves" --set "top moss_block"
    #[arg(long)]
    set: Vec<String>,
    /// vorhandenes Graustufenbild statt Rauschen
    #[arg(long)]
    file: Option<PathBuf>,
}

fn dims<const N: usize>(s: &str, what: &str) -> Result<[usize; N]> {
    let v: Vec<usize> = s.split('x').map(|x| x.trim().parse()).collect::<Result<_, _>>().map_err(|_| anyhow!("{what} «{s}» ungültig"))?;
    v.try_into().map_err(|_| anyhow!("{what} «{s}»: {N} Zahlen mit x dazwischen erwartet"))
}

fn write(path: &Path, b: impl AsRef<[u8]>) -> Result<()> {
    sandbox::write(path, b)?;
    println!("geschrieben: {}", path.display());
    Ok(())
}

fn render_to(p: &Plan, v: &ViewArgs, path: &Path) -> Result<()> {
    let [w, h] = dims::<2>(&v.size, "--size")?.map(|x| x as u32);
    let names: Vec<String> = if v.view.is_empty() { ["se", "nw", "south", "top"].map(String::from).to_vec() } else { v.view.clone() };
    let center = match &v.center {
        Some(c) => Some(c.split(',').map(|x| x.trim().parse::<f64>()).collect::<Result<Vec<_>, _>>().ok().and_then(|v| <[f64; 3]>::try_from(v).ok()).ok_or_else(|| anyhow!("--center: erwartet x,y,z"))?),
        None => None,
    };
    ensure!(v.zoom.is_finite() && v.zoom > 0.0, "--zoom muss grösser als 0 sein");
    let mut cams = Vec::new();
    for n in &names {
        let mut c = planview::camera(n).ok_or_else(|| anyhow!("Ansicht «{n}» unbekannt (north south east west ne nw se sw top oder yaw,pitch)"))?;
        c.zoom = v.zoom;
        c.center = center;
        cams.push(c);
    }
    let g = p.ground as i64;
    let mut keep = ([0, -g, 0], [p.size[0] as i64 - 1, p.size[1] as i64 - 1 - g, p.size[2] as i64 - 1]);
    for k in &v.keep {
        let k = k.replace(' ', "");
        let (ax, rest) = k.split_at(k.chars().next().map_or(0, |c| c.len_utf8()));
        let i = ["x", "y", "z"].iter().position(|a| *a == ax);
        let (op, num) = rest.split_at(rest.find(|c: char| c.is_ascii_digit() || c == '-').unwrap_or(rest.len()));
        let (Some(i), Ok(n)) = (i, num.parse::<i64>()) else { bail!("--keep «{k}»: erwartet z. B. y<5 oder z>=10") };
        match op {
            "<" => keep.1[i] = keep.1[i].min(n - 1),
            "<=" => keep.1[i] = keep.1[i].min(n),
            ">" => keep.0[i] = keep.0[i].max(n + 1),
            ">=" => keep.0[i] = keep.0[i].max(n),
            "=" => (keep.0[i], keep.1[i]) = (n, n),
            _ => bail!("--keep «{k}»: erwartet <, <=, >, >= oder ="),
        }
    }
    let o = planview::Opts { width: w, height: h, aa: v.aa, night: v.night, assets: v.assets.clone(), keep: (!v.keep.is_empty()).then_some(keep), cam: cams[0].clone() };
    let img = planview::sheet(p, &cams, if cams.len() > 3 { 2 } else { cams.len() as u32 }, (w, h), &o)?;
    write(path, blockforge::render::encode_png(&img)?)?;
    println!("Ansichten: {}", names.join(" | "));
    Ok(())
}

fn beside(input: &Path, name: &str) -> PathBuf {
    input.parent().unwrap_or(Path::new(".")).join(name)
}

fn summary(p: &Plan) -> String {
    format!("{}: {}x{}x{} (Keller {}), {} Blöcke, {} Arten", p.name, p.size[0], p.size[1], p.size[2], p.ground, p.count(), p.stats().len())
}

pub fn bau(cmd: BauCmd) -> Result<ExitCode> {
    match cmd {
        BauCmd::Build { input, out } => {
            let p = plan::load(&input)?;
            let out = if out.is_empty() { vec![beside(&input, &format!("{}.nbt", p.name))] } else { out };
            for f in &out {
                ensure!(sandbox::real_path(f) != sandbox::real_path(&input), "{} würde die Eingabe überschreiben", f.display());
                plan::save(&p, f)?;
                println!("geschrieben: {}", f.display());
            }
            println!("{}", summary(&p));
            report(&plancheck::check(&p, &plancheck::Opts { assets: vec![], light: false }), false)
        }
        BauCmd::Check { input, light, json, assets } => {
            let p = plan::load(&input)?;
            report(&plancheck::check(&p, &plancheck::Opts { assets, light }), json)
        }
        BauCmd::Render { input, out, v } => {
            let p = plan::load(&input)?;
            render_to(&p, &v, &out.unwrap_or_else(|| beside(&input, &format!("{}_bild.png", p.name))))?;
            Ok(ExitCode::SUCCESS)
        }
        BauCmd::Cut { input, at } => {
            let p = plan::load(&input)?;
            let mut axis = "y";
            for a in at.split(',') {
                let v = match a.split_once('=') {
                    Some((k, v)) => {
                        axis = k.trim();
                        v
                    }
                    None => a,
                };
                let i = ["x", "y", "z"].iter().position(|k| *k == axis).ok_or_else(|| anyhow!("Schnitt «{a}»: erwartet y=3, x=10 oder z=4"))?;
                println!("{}", planview::cut(&p, i, v.trim().parse().map_err(|_| anyhow!("Schnitt «{a}»: Zahl fehlt"))?)?);
            }
            Ok(ExitCode::SUCCESS)
        }
        BauCmd::Info { input, json } => {
            let p = plan::load(&input)?;
            if json {
                let blocks: serde_json::Map<String, serde_json::Value> = p.stats().into_iter().map(|(n, k)| (n, k.into())).collect();
                println!("{}", serde_json::json!({ "name": p.name, "size": p.size, "ground": p.ground, "count": p.count(), "blocks": blocks, "marks": p.marks }));
            } else {
                println!("{}", summary(&p));
                for (n, k) in p.stats() {
                    println!("{k:>8} {n}");
                }
                for (n, m) in &p.marks {
                    println!("Marke {n}: {} {} {}", m[0], m[1], m[2]);
                }
            }
            Ok(ExitCode::SUCCESS)
        }
        BauCmd::Pack { input, res, modid, id, biomes, spacing, new_folder } => {
            let p = plan::load(&input)?;
            let id = id.unwrap_or_else(|| p.name.to_lowercase());
            for n in [&modid, &id] {
                ensure!(!n.is_empty() && !n.contains("..") && n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-./".contains(c)), "«{n}»: nur Kleinbuchstaben, Ziffern, _ - . /");
            }
            let diags = plancheck::check(&p, &plancheck::Opts { assets: vec![], light: false });
            if validate::has_errors(&diags) {
                return report(&diags, false);
            }
            write(&res.join(format!("data/{modid}/{}/{id}.nbt", if new_folder { "structure" } else { "structures" })), plan::to_nbt(&p)?)?;
            println!("im Spiel: /place template {modid}:{id}");
            if let Some(b) = &biomes {
                if p.size[0].max(p.size[2]) > 128 {
                    eprintln!("Hinweis: breiter als 128 Blöcke. Die Weltgenerierung über Jigsaw kann den Rand abschneiden, in mehrere Teile zerlegen.");
                }
                for (f, v) in plan::worldgen(&modid, &id, b, spacing, p.ground as i64) {
                    write(&res.join(f), serde_json::to_string_pretty(&v)? + "\n")?;
                }
                println!("im Spiel: /locate structure {modid}:{id}");
            }
            report(&diags, false)
        }
        BauCmd::Model { input, cell, out, name, assets } => {
            let p = plan::load(&input)?;
            ensure!((0.05..=16.0).contains(&cell), "--cell 0.05..16");
            let states = p.states();
            let skins: Vec<_> = states.iter().map(|s| blockforge::blocks::skin(s, &assets)).collect();
            let [w, h, d] = p.size;
            let mut g = voxel::Grid::new(w, h, d, cell, [-(w as f64) * cell / 2.0, 0.0, -(d as f64) * cell / 2.0]);
            for y in 0..h {
                for z in 0..d {
                    for x in 0..w {
                        let c = p.cells[p.at(x, y, z)];
                        // half blocks count, thin things (torches, flowers) would become lumps
                        use blockforge::blocks::Shape::*;
                        let i = g.idx(x, y, z);
                        g.fill[i] = !Plan::empty(c) && matches!(states[c as usize].shape(), Full | Fluid | Slab | Stairs | Fence | Wall | Pane | Door | Chest | Bed | Trapdoor);
                    }
                }
            }
            let col = |x: usize, y: usize, z: usize, n: [i64; 3]| {
                let c = &skins[p.cells[p.at(x, y, z)] as usize].rgb[if n[1] > 0 { 0 } else if n[1] < 0 { 2 } else { 1 }];
                [c[0], c[1], c[2], 255]
            };
            let name = name.unwrap_or_else(|| p.name.clone());
            let (model, tex) = voxel::to_model(&g, &name, &col);
            println!("{} Würfel, Textur {}x{}", model.bones[0].cubes.len(), tex.w, tex.h);
            let sc = blockforge::scene::Scene { model, tex, notes: vec![], tex_path: None };
            for f in blockforge::scene::save(&sc, &out.unwrap_or_else(|| beside(&input, "")), &name)? {
                println!("geschrieben: {}", f.display());
            }
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn report(d: &[validate::Diag], json: bool) -> Result<ExitCode> {
    let errors = d.iter().filter(|x| x.level == validate::Level::Error).count();
    if json {
        let l: Vec<_> = d.iter().map(|x| serde_json::json!({ "level": if x.level == validate::Level::Error { "error" } else { "warning" }, "code": x.code, "message": x.msg })).collect();
        println!("{}", serde_json::json!({ "errors": errors, "warnings": d.len() - errors, "diagnostics": l }));
    } else {
        d.iter().for_each(|x| println!("{x}"));
        println!("{errors} Fehler, {} Warnungen", d.len() - errors);
    }
    Ok(if errors > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS })
}

pub fn terrain(a: TerrainArgs) -> Result<ExitCode> {
    let [w, h, d] = dims::<3>(&a.size, "--size")?;
    ensure!(!a.out.is_empty() || a.render.is_some(), "-o <datei> oder --render <bild.png> fehlt");
    let file = a.file.as_ref().map(|f| std::path::absolute(f)).transpose()?;
    ensure!(file.as_ref().is_none_or(|f| !f.to_string_lossy().contains(char::is_whitespace)), "--file: Pfad ohne Leerzeichen angeben");
    let line = format!("terrain {} seed {} {} {}", a.kind, a.seed, file.map_or(String::new(), |f| format!("file {}", f.display())), a.set.join(" "));
    let image = |f: &Path| f.extension().is_some_and(|e| e == "png" || e == "r16");
    for f in a.out.iter().filter(|f| image(f)) {
        // heights only: larger than any plan may be
        ensure!((2..=8193).contains(&w) && (2..=8193).contains(&d), "Höhenbild 2..8193 Punkte je Seite");
        let o = blockforge::bau::terrain_line(&line)?;
        let hs = terrain::heights(&o, w, d);
        write(f, if f.extension().is_some_and(|e| e == "r16") { terrain::r16(&hs) } else { terrain::png16(&hs, w, d)? })?;
    }
    if a.render.is_some() || a.out.iter().any(|f| !image(f)) {
        let p = blockforge::bau::compile(&format!("plan {} size {w} {h} {d}\n{line}", a.kind), Path::new("."))?;
        for f in a.out.iter().filter(|f| !image(f)) {
            plan::save(&p, f)?;
            println!("geschrieben: {}", f.display());
        }
        if let Some(r) = &a.render {
            // a cavern is closed: take the lid off
            let keep = if a.kind == "cavern" { vec![format!("y<{}", h / 2)] } else { vec![] };
            let v = ViewArgs { view: vec!["se".into()], size: "960x640".into(), aa: 2, zoom: 1.0, center: None, night: false, keep, assets: vec![] };
            render_to(&p, &v, r)?;
        }
        println!("{}", summary(&p));
    }
    Ok(ExitCode::SUCCESS)
}
