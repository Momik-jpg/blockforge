//! Commands `addon`, `batch`, `icon`, `sprite`, `hitbox`.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use anyhow::{anyhow, bail, ensure, Result};
use clap::{Parser, Subcommand};

use blockforge::{addon, modeltools, sandbox, scene, studio, texture};

#[derive(Subcommand)]
pub enum AddonCmd {
    /// Gefundene Add-ons (Ordner addons/ hier oder darüber, dazu BLOCKFORGE_ADDONS)
    List,
    /// Regeln, Farben, Bauteile, Vorlagen und Rezepte eines Add-ons
    Info { name: String },
    /// Rezept ausführen, z. B. addon run umr/mob in=wolf.bf
    Run {
        recipe: String,
        /// name=wert
        params: Vec<String>,
        /// nur zeigen, was laufen würde
        #[arg(long)]
        dry: bool,
    },
    /// Neues, leeres Add-on anlegen
    New { name: String },
}

fn write(p: &Path, b: impl AsRef<[u8]>) -> Result<()> {
    if let Some(d) = p.parent().filter(|d| !d.as_os_str().is_empty()) {
        sandbox::create_dir_all(d)?;
    }
    sandbox::write(p, b)?;
    println!("geschrieben: {}", p.display());
    Ok(())
}

pub fn addon(cmd: AddonCmd) -> Result<ExitCode> {
    match cmd {
        AddonCmd::List => {
            let (list, bad) = addon::all();
            for a in &list {
                println!("{:<14} {} {}", a.name, a.version, a.about);
            }
            if list.is_empty() {
                println!("Keine Add-ons gefunden. Ordner addons/<name>/addon.json anlegen (blockforge addon new <name>) oder BLOCKFORGE_ADDONS setzen.");
            }
            bad.iter().for_each(|b| eprintln!("FEHLER {b}"));
            Ok(if bad.is_empty() { ExitCode::SUCCESS } else { ExitCode::from(1) })
        }
        AddonCmd::Info { name } => {
            let (list, _) = addon::all();
            let a = list.iter().find(|a| a.name == name).ok_or_else(|| anyhow!("Add-on «{name}» nicht gefunden (blockforge addon list)"))?;
            println!("{} {}: {}\nOrdner {}\nLizenz {} · {}", a.name, a.version, a.about, a.dir.display(), a.license, a.author);
            let row = |t: &str, v: Vec<String>| {
                if !v.is_empty() {
                    println!("{t}: {}", v.join(", "));
                }
            };
            row("Regeln (check --profile)", a.profiles.keys().map(|k| format!("{name}/{k}")).collect());
            row("Farbreihen (tex --ramp)", a.palettes.keys().map(|k| format!("{name}/{k}")).collect());
            row("Materialsätze (paint --mat-set)", a.materials.keys().map(|k| format!("{name}/{k}")).collect());
            row("Bauteile (include)", addon::files(a, "parts").iter().map(|k| format!("{name}/{k}")).collect());
            row("Vorlagen (new)", addon::files(a, "templates").iter().map(|k| format!("{name}/{k}")).collect());
            for (k, r) in &a.recipes {
                println!("Rezept {name}/{k}: {}", r.about);
                println!("  addon run {name}/{k} {}", r.params.iter().map(|(p, d)| format!("{p}={}", d.as_deref().unwrap_or("…"))).collect::<Vec<_>>().join(" "));
                r.steps.iter().for_each(|s| println!("    {s}"));
            }
            Ok(ExitCode::SUCCESS)
        }
        AddonCmd::Run { recipe, params, dry } => {
            let (_, r) = addon::find("Rezept", &recipe, |a| &a.recipes)?;
            let given = params.iter().map(|p| p.split_once('=').map(|(a, b)| (a.to_string(), b.to_string())).ok_or_else(|| anyhow!("«{p}»: erwartet name=wert"))).collect::<Result<Vec<_>>>()?;
            steps(r.lines(&given)?, dry, false)
        }
        AddonCmd::New { name } => {
            ensure!(!name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_'), "Name: nur Buchstaben, Ziffern, - und _");
            let f = Path::new("addons").join(&name).join("addon.json");
            ensure!(!f.exists(), "{} gibt es schon", f.display());
            let v = serde_json::json!({
                "name": name, "version": "1.0", "about": "Kurz beschreiben", "author": "", "license": "privat",
                "profiles": { "mob": { "max_cubes": 60, "min_cube": 1, "confetti_max": 1.5, "slits": true, "clips": ["idle", "walk"] } },
                "palettes": { "eis": ["#1b2b4a", "#3f7fb5", "#a9e2f5", "#f4fdff"] },
                "materials": { "drache": ["*=scales", "*horn*=horn"] },
                "recipes": { "ansehen": { "about": "Prüfen und Bild", "params": { "in": null, "bild": "{in}.png" }, "steps": ["check {in} --profile mob --summary", "render {in} --view sheet -o {bild}"] } }
            });
            write(&f, serde_json::to_string_pretty(&v)? + "\n")?;
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn steps(list: Vec<Vec<String>>, dry: bool, keep: bool) -> Result<ExitCode> {
    let n = list.len();
    let mut bad = 0;
    for (i, args) in list.into_iter().enumerate() {
        println!("[{}/{n}] {}", i + 1, args.join(" "));
        if dry {
            continue;
        }
        let r = match args.first().map(String::as_str) {
            Some("serve" | "mcp" | "batch") => Err(anyhow!("«{}» geht nicht in einer Folge", args[0])),
            _ => crate::Cli::try_parse_from(std::iter::once("blockforge".to_string()).chain(args)).map_err(|e| anyhow!("{}", e.to_string().trim())).and_then(crate::run),
        };
        let ok = match r {
            Ok(c) => c == ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("FEHLER {e:#}");
                false
            }
        };
        if !ok {
            bad += 1;
            if !keep {
                eprintln!("Abgebrochen bei Schritt {} von {n}. Mit --keep weiterlaufen lassen.", i + 1);
                return Ok(ExitCode::from(1));
            }
        }
    }
    Ok(if bad == 0 { ExitCode::SUCCESS } else { ExitCode::from(1) })
}

pub fn batch(file: Option<PathBuf>, cmds: Vec<String>, keep: bool) -> Result<ExitCode> {
    let text = match &file {
        _ if !cmds.is_empty() => cmds.join("\n"),
        Some(f) if f.as_os_str() != "-" => sandbox::read_string(f)?,
        Some(_) => {
            let mut s = String::new();
            std::io::stdin().take(4 << 20).read_to_string(&mut s)?;
            s
        }
        None => bail!("Datei, - (Eingabe) oder -c \"befehl\" angeben"),
    };
    let list = text
        .lines()
        .map(|l| addon::words(l.trim().strip_prefix("blockforge ").unwrap_or(l)))
        .collect::<Result<Vec<_>>>()?
        .into_iter()
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>();
    ensure!(!list.is_empty() && list.len() <= 500, "1 bis 500 Befehle");
    steps(list, false, keep)
}

#[derive(clap::Args)]
pub struct IconArgs {
    input: PathBuf,
    #[arg(short, long)]
    out: Option<PathBuf>,
    #[arg(long, default_value_t = 32)]
    size: u32,
    /// Blickrichtung drehung,neigung
    #[arg(long, default_value = "-35,25", allow_hyphen_values = true)]
    cam: String,
    /// höchstens so viele Farben (0 = alle)
    #[arg(long, default_value_t = 16)]
    colors: usize,
    /// ohne dunklen Rand
    #[arg(long)]
    no_outline: bool,
    #[arg(long)]
    texture: Option<PathBuf>,
}

pub fn icon(a: IconArgs) -> Result<ExitCode> {
    let sc = scene::load(&a.input, a.texture.as_deref(), None)?;
    let cam = studio::Camera::parse(&a.cam).ok_or_else(|| anyhow!("--cam «{}»: erwartet drehung,neigung", a.cam))?;
    let t = modeltools::icon(&sc.model, &sc.tex, &cam, a.size, a.colors, !a.no_outline)?;
    let out = a.out.unwrap_or_else(|| a.input.parent().unwrap_or(Path::new("")).join(format!("{}_icon.png", sc.model.name)));
    write(&out, texture::encode_png(&t)?)?;
    Ok(ExitCode::SUCCESS)
}

#[derive(clap::Args)]
pub struct SpriteArgs {
    /// Gezeichnetes Item als PNG
    input: PathBuf,
    #[command(flatten)]
    out: crate::OutArgs,
    /// Länge der längeren Bildseite in Modellpixeln
    #[arg(long, default_value_t = 32.0)]
    length: f64,
    /// Dicke in Modellpixeln
    #[arg(long, default_value_t = 0.8)]
    thick: f64,
}

pub fn sprite(a: SpriteArgs) -> Result<ExitCode> {
    let tex = texture::Texture::load_png(&a.input)?;
    let name = a.out.name.clone().unwrap_or_else(|| a.input.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or("item".into()));
    let m = modeltools::sprite(&tex, &name, a.length, a.thick)?;
    println!("{} flache Teile, {} dick", m.bones[0].cubes.len(), a.thick);
    let dir = a.out.out.clone().unwrap_or_else(|| a.input.parent().unwrap_or(Path::new("")).to_path_buf());
    crate::save_out(&scene::Scene { model: m, tex, tex_path: None, notes: vec![] }, &dir, &name, a.out.bf)
}

pub fn hitbox(input: &Path, boxes: usize, json: bool) -> Result<ExitCode> {
    let m = scene::load_model(input)?;
    ensure!((1..=64).contains(&boxes), "--boxes 1 bis 64");
    let h = modeltools::hitbox(&m, boxes);
    if json {
        println!("{}", serde_json::to_string_pretty(&serde_json::json!({"width": h.width, "height": h.height, "eye": h.eye, "full": h.full, "reach": h.reach.iter().map(|r| serde_json::json!({"clip": r.0, "blocks": r.1, "time": r.2})).collect::<Vec<_>>(), "boxes": h.boxes}))?);
        return Ok(ExitCode::SUCCESS);
    }
    println!("Trefferbox {} x {} Blöcke (Körper ohne Schwanz, Flügel, Hörner, Waffen); alles zusammen {:.2} x {:.2} x {:.2}", h.width, h.height, h.full[0], h.full[1], h.full[2]);
    for (c, z, t) in &h.reach {
        println!("Angriff «{c}»: reicht {z:.2} Blöcke nach vorne, am weitesten nach {t:.2} s; über die Box hinaus {:.2}", (z - h.width / 2.0).max(0.0));
    }
    print!("{}", h.java());
    Ok(ExitCode::SUCCESS)
}
