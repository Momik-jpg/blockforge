use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use blockforge::{export::geo, load, model::Model, render, validate};

#[derive(Parser)]
#[command(name = "blockforge", version, about = "GeckoLib-Modelle aus einer Textbeschreibung bauen")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Clone, Copy, ValueEnum)]
enum Target {
    /// GeckoLib 4 (MC 1.20.1/1.21.1): assets/<modid>/geo/
    Gl4,
    /// GeckoLib 5 (MC 1.21.5+): assets/<modid>/geckolib/models/
    Gl5,
}

#[derive(Subcommand)]
enum Cmd {
    /// .bf -> .geo.json (bricht bei Fehlern aus `check` ab)
    Build {
        input: PathBuf,
        /// Ausgabedatei; Standard: <modell>.geo.json neben der Eingabe
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Statt -o: in einen Mod-Ressourcenordner schreiben (z. B. src/main/resources)
        #[arg(long, requires = "modid", conflicts_with = "out")]
        assets: Option<PathBuf>,
        #[arg(long)]
        modid: Option<String>,
        #[arg(long, value_enum, default_value = "gl4")]
        target: Target,
        /// Auch bei Warnungen nicht abbrechen (Fehler brechen immer ab)
        #[arg(long)]
        force: bool,
    },
    /// Prüft eine .bf oder .geo.json auf typische Modellfehler
    Check { input: PathBuf },
    /// Zeigt Bone-Baum, Würfel und Texturbelegung
    Info { input: PathBuf },
    /// Vorschaubild als PNG (Standard: 2x2-Blatt vorne | Seite / oben | schräg)
    Render {
        input: PathBuf,
        /// Ausgabedatei; Standard: <modell>.png neben der Eingabe
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// sheet, front, side, top oder iso
        #[arg(long, default_value = "sheet")]
        view: String,
        /// Bone drehen, z. B. --pose right_arm=-90,0,0 (Grad, mehrfach möglich)
        #[arg(long)]
        pose: Vec<String>,
        /// Kantenlänge pro Ansicht in Pixeln
        #[arg(long, default_value_t = 256)]
        size: u32,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("FEHLER {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run(cli: Cli) -> anyhow::Result<ExitCode> {
    match cli.cmd {
        Cmd::Build { input, out, assets, modid, target, force } => {
            let m = load(&input)?;
            let diags = validate::check(&m);
            for d in &diags {
                eprintln!("{d}");
            }
            if validate::has_errors(&diags) || (!diags.is_empty() && !force) {
                eprintln!("Abgebrochen. Probleme beheben oder bei reinen Warnungen --force verwenden.");
                return Ok(ExitCode::from(1));
            }
            let path = match (out, assets, modid) {
                (Some(o), _, _) => o,
                (None, Some(a), Some(id)) => {
                    let dir = match target {
                        Target::Gl4 => a.join("assets").join(&id).join("geo"),
                        Target::Gl5 => a.join("assets").join(&id).join("geckolib").join("models"),
                    };
                    dir.join(format!("{}.geo.json", m.name))
                }
                _ => input
                    .parent()
                    .unwrap_or(Path::new("."))
                    .join(format!("{}.geo.json", m.name)),
            };
            if let Some(dir) = path.parent() {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&path, geo::pretty(&geo::to_json(&m)))?;
            println!("geschrieben: {}", path.display());
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Check { input } => {
            let m = load(&input)?;
            let diags = validate::check(&m);
            for d in &diags {
                println!("{d}");
            }
            let errors = diags.iter().filter(|d| d.level == validate::Level::Error).count();
            println!("{} Fehler, {} Warnungen", errors, diags.len() - errors);
            Ok(if errors > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS })
        }
        Cmd::Info { input } => {
            info(&load(&input)?);
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Render { input, out, view, pose, size } => {
            let m = load(&input)?;
            let pose = render::parse_pose(&pose).map_err(anyhow::Error::msg)?;
            for name in pose.keys() {
                if m.bone(name).is_none() {
                    anyhow::bail!("Pose für unbekannten Bone «{name}»");
                }
            }
            let size = size.clamp(32, 2048);
            let img = if view == "sheet" {
                render::render_sheet(&m, &pose, size)
            } else {
                let v = render::View::parse(&view)
                    .ok_or_else(|| anyhow::anyhow!("--view «{view}»: erlaubt sind sheet, front, side, top, iso"))?;
                render::render_view(&m, &pose, v, size, None)
            };
            let path = out.unwrap_or_else(|| {
                input.parent().unwrap_or(Path::new(".")).join(format!("{}.png", m.name))
            });
            render::write_png(&img, &path)?;
            println!("geschrieben: {}", path.display());
            Ok(ExitCode::SUCCESS)
        }
    }
}

fn info(m: &Model) {
    println!("Modell {} · Textur {}x{}", m.name, m.tex_w, m.tex_h);
    fn walk(m: &Model, parent: Option<&str>, depth: usize) {
        for b in m.bones.iter().filter(|b| b.parent.as_deref() == parent) {
            println!("{}{}  pivot {:?}", "  ".repeat(depth), b.name, b.pivot);
            for c in &b.cubes {
                println!("{}  · {}  from {:?} size {:?} uv {:?}", "  ".repeat(depth), c.name, c.from, c.size, c.uv);
            }
            walk(m, Some(&b.name), depth + 1);
        }
    }
    walk(m, None, 0);
    let used: u32 = m
        .bones
        .iter()
        .flat_map(|b| &b.cubes)
        .map(|c| {
            let (w, h) = c.box_uv_footprint();
            w * h
        })
        .sum();
    let total = m.tex_w * m.tex_h;
    println!("Texturbelegung ca. {}% ({} von {} Texeln, geteilte UV doppelt gezählt)", used * 100 / total.max(1), used, total);
}
