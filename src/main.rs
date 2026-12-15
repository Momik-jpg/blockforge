use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use blockforge::{anim, export::geo, load, model::Model, render, texture, validate, web};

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
        /// Pose aus dieser Animation nehmen (Name wie in der .bf)
        #[arg(long)]
        anim: Option<String>,
        /// Zeitpunkt in Sekunden für --anim
        #[arg(long, default_value_t = 0.0)]
        time: f64,
        /// Ohne Textur, jeder Bone in einer Farbe
        #[arg(long)]
        flat: bool,
        /// Mit dem Testmuster (R L O U V H) statt der echten Textur
        #[arg(long, conflicts_with = "flat")]
        uv_test: bool,
    },
    /// Schreibt nur die Textur als PNG (aus den Farben der .bf)
    Texture {
        input: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// Testmuster: jede Seite eigene Farbe und Buchstabe
        /// (R=rechts, L=links, O=oben, U=unten, V=vorne, H=hinten)
        #[arg(long)]
        uv_test: bool,
    },
    /// Eine HTML-Datei mit 3D-Ansicht und Animations-Player (ohne Internet, ohne Server)
    Web {
        input: PathBuf,
        #[arg(short, long)]
        out: Option<PathBuf>,
    },
    /// Live-Ansicht im Browser: lädt neu, sobald die .bf gespeichert wird (nur auf diesem PC erreichbar)
    Serve {
        input: PathBuf,
        #[arg(long, default_value_t = 8765)]
        port: u16,
    },
}

fn base_dir(input: &Path) -> &Path {
    input.parent().unwrap_or(Path::new("."))
}

fn write_file(path: &Path, text: &str) -> anyhow::Result<()> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir)?;
        }
    }
    std::fs::write(path, text)?;
    println!("geschrieben: {}", path.display());
    Ok(())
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
            let (assets_dir, mod_id) = (assets.clone(), modid.clone());
            let (path, anim_path) = match (out, assets, modid) {
                (Some(o), _, _) => {
                    let dir = o.parent().unwrap_or(Path::new(".")).to_path_buf();
                    (o, dir.join(format!("{}.animation.json", m.name)))
                }
                (None, Some(a), Some(id)) => {
                    let base = a.join("assets").join(&id);
                    let (geo_dir, anim_dir) = match target {
                        Target::Gl4 => (base.join("geo"), base.join("animations")),
                        Target::Gl5 => (base.join("geckolib").join("models"), base.join("geckolib").join("animations")),
                    };
                    (geo_dir.join(format!("{}.geo.json", m.name)), anim_dir.join(format!("{}.animation.json", m.name)))
                }
                _ => {
                    let dir = input.parent().unwrap_or(Path::new("."));
                    (dir.join(format!("{}.geo.json", m.name)), dir.join(format!("{}.animation.json", m.name)))
                }
            };
            write_file(&path, &geo::pretty(&geo::to_json(&m)))?;
            if !m.animations.is_empty() {
                write_file(&anim_path, &geo::pretty(&anim::to_json(&m)))?;
            }
            // texture: only generated ones are written; a `texture … file …` PNG belongs to the user
            if m.look.file.is_none() {
                let tex_path = match (&assets_dir, &mod_id) {
                    (Some(a), Some(id)) => a.join("assets").join(id).join("textures").join("entity").join(format!("{}.png", m.name)),
                    _ => path.parent().unwrap_or(Path::new(".")).join(format!("{}.png", m.name)),
                };
                if let Some(dir) = tex_path.parent() {
                    std::fs::create_dir_all(dir)?;
                }
                texture::generate(&m).write_png(&tex_path)?;
                println!("geschrieben: {}", tex_path.display());
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Texture { input, out, uv_test } => {
            let m = load(&input)?;
            let tex = if uv_test { texture::debug(&m) } else { texture::for_model(&m, base_dir(&input))? };
            let path = out.unwrap_or_else(|| {
                let suffix = if uv_test { "_uvtest" } else { "" };
                base_dir(&input).join(format!("{}{suffix}.png", m.name))
            });
            tex.write_png(&path)?;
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
        Cmd::Web { input, out } => {
            let m = load(&input)?;
            let diags = validate::check(&m);
            let path = out.unwrap_or_else(|| {
                input.parent().unwrap_or(Path::new(".")).join(format!("{}.html", m.name))
            });
            let tex = texture::for_model(&m, base_dir(&input))?;
            write_file(&path, &web::static_page(&m, &diags, Some(&tex)))?;
            println!("Im Browser öffnen: {}", path.display());
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Serve { input, port } => {
            web::serve(&input, port)?;
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Render { input, out, view, pose: pose_args, size, anim: anim_name, time, flat, uv_test } => {
            let m = load(&input)?;
            let mut pose = render::Pose::new();
            if let Some(n) = &anim_name {
                let a = m
                    .animations
                    .iter()
                    .find(|a| &a.name == n)
                    .ok_or_else(|| anyhow::anyhow!("Animation «{n}» gibt es nicht"))?;
                pose = anim::pose_at(a, time);
            }
            // explicit --pose rotations are added on top of the animation
            for (bone, extra) in render::parse_pose(&pose_args).map_err(anyhow::Error::msg)? {
                let p = pose.entry(bone).or_default();
                for i in 0..3 {
                    p.rot[i] += extra.rot[i];
                }
            }
            for name in pose.keys() {
                if m.bone(name).is_none() {
                    anyhow::bail!("Pose für unbekannten Bone «{name}»");
                }
            }
            let size = size.clamp(32, 2048);
            let tex = if flat {
                None
            } else if uv_test {
                Some(texture::debug(&m))
            } else {
                Some(texture::for_model(&m, base_dir(&input))?)
            };
            let img = if view == "sheet" {
                render::render_sheet(&m, &pose, size, tex.as_ref())
            } else {
                let v = render::View::parse(&view)
                    .ok_or_else(|| anyhow::anyhow!("--view «{view}»: erlaubt sind sheet, front, side, top, iso"))?;
                render::render_view(&m, &pose, v, size, None, tex.as_ref())
            };
            // "_preview" so it never overwrites the texture <model>.png
            let path = out.unwrap_or_else(|| base_dir(&input).join(format!("{}_preview.png", m.name)));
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
