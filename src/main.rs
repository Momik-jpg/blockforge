use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use blockforge::{build, load, mcp, model::Model, render, texture, validate, web};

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
    Check {
        input: PathBuf,
        /// Ausgabe als JSON (für Skripte und KI)
        #[arg(long)]
        json: bool,
        /// Zusätzliche Regeln: umr = UMR-Styleguide (Rig, 1-px-Minimum, Texturgrösse, Kontrast)
        #[arg(long)]
        profile: Option<String>,
    },
    /// Zeigt Bone-Baum, Würfel und Texturbelegung
    Info {
        input: PathBuf,
        /// Ausgabe als JSON (für Skripte und KI)
        #[arg(long)]
        json: bool,
    },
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
        /// Nahansicht: Kamera auf diesen Bone und alles, was daran hängt (z. B. --focus head)
        #[arg(long)]
        focus: Option<String>,
        /// Filmstreifen: so viele gleichmässig verteilte Zeitpunkte von --anim (2 bis 12)
        #[arg(long, requires = "anim")]
        frames: Option<u32>,
        /// Vorher-nachher: diese ältere Fassung links bzw. oben, mit derselben Kamera
        #[arg(long)]
        compare: Option<PathBuf>,
    },
    /// Blockbench-Projekt (.bbmodel, GeckoLib-Format) mit Textur und Animationen
    Bbmodel {
        input: PathBuf,
        /// Standard: <modell>.bbmodel neben der Eingabe
        #[arg(short, long)]
        out: Option<PathBuf>,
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
    /// Neue .bf aus einer Vorlage (ohne Vorlage: Liste anzeigen)
    New {
        /// biped, quadruped, flyer, spider, slime
        template: Option<String>,
        /// Modellname (Standard: Name der Vorlage)
        name: Option<String>,
        #[arg(short, long)]
        out: Option<PathBuf>,
        #[arg(long)]
        force: bool,
    },
    /// Bestehendes Modell (.geo.json, optional .animation.json und Textur) in eine .bf umwandeln
    Import {
        input: PathBuf,
        /// Ziel-.bf; Standard: <modell>.bf neben der Eingabe
        #[arg(short, long)]
        out: Option<PathBuf>,
        /// .animation.json; Standard: wird neben der Datei oder in ../animations gesucht
        #[arg(long)]
        anim: Option<PathBuf>,
        /// Textur-PNG; Standard: wird neben der Datei oder in ../textures/entity gesucht
        #[arg(long)]
        texture: Option<PathBuf>,
        /// Überschreibt eine bestehende .bf
        #[arg(long)]
        force: bool,
    },
    /// MCP-Server über stdio für KI-Assistenten (Claude Code u. a.)
    Mcp {
        /// Nur Dateien in diesem Ordner dürfen gelesen und geschrieben werden (Standard: aktueller Ordner)
        #[arg(long)]
        root: Option<PathBuf>,
    },
    /// Live-Ansicht im Browser: lädt neu, sobald die .bf gespeichert wird (mit --lan auch auf dem Handy im selben WLAN)
    Serve {
        input: PathBuf,
        #[arg(long, default_value_t = 8765)]
        port: u16,
        /// Auch im lokalen Netz erreichbar machen (z. B. Handy im selben WLAN). Der Server liefert nur diese Ansicht aus.
        #[arg(long)]
        lan: bool,
    },
}

struct Imported {
    model: Model,
    texture: Option<PathBuf>,
    notes: Vec<String>,
}

/// Loads a .geo.json and finds its animation file and texture next to it or in the usual
/// GeckoLib folders (geo/ -> ../animations, ../textures/entity).
fn import_files(input: &Path, anim_file: Option<PathBuf>, tex_file: Option<PathBuf>) -> anyhow::Result<Imported> {
    let text = std::fs::read_to_string(input)?;
    let v: serde_json::Value = serde_json::from_str(&text)?;
    let mut m = blockforge::export::geo::from_json(&v).map_err(anyhow::Error::msg)?;
    let mut notes = Vec::new();
    if m.has_mesh {
        notes.push("Das Modell enthält Meshes; GeckoLib zeichnet sie nicht, die .bf lässt sie weg".into());
    }
    let dir = base_dir(input);
    let stem = input.file_name().and_then(|f| f.to_str()).unwrap_or("").trim_end_matches(".json").trim_end_matches(".geo").to_string();
    let find = |cands: Vec<PathBuf>| cands.into_iter().find(|p| p.is_file());
    let anim_path = anim_file.or_else(|| {
        find(vec![
            dir.join(format!("{stem}.animation.json")),
            dir.join("..").join("animations").join(format!("{stem}.animation.json")),
            dir.join("..").join("..").join("animations").join(format!("{stem}.animation.json")),
        ])
    });
    if let Some(p) = &anim_path {
        let a: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(p)?)?;
        notes.extend(blockforge::import::animations_from_json(&mut m, &a));
        eprintln!("Animationen aus {}", p.display());
    }
    let texture = tex_file.or_else(|| {
        find(vec![
            dir.join(format!("{stem}.png")),
            dir.join("..").join("textures").join("entity").join(format!("{stem}.png")),
            dir.join("..").join("..").join("textures").join("entity").join(format!("{stem}.png")),
        ])
    });
    if let Some(t) = &texture {
        eprintln!("Textur {}", t.display());
    }
    Ok(Imported { model: m, texture, notes })
}

/// Path of `p` as seen from `dir`: just the file name when it is in `dir`, otherwise absolute.
fn relative_to(p: &Path, dir: &Path) -> String {
    let abs = |x: &Path| std::path::absolute(x).unwrap_or_else(|_| x.to_path_buf());
    let (p, d) = (abs(p), abs(dir));
    match p.strip_prefix(&d) {
        Ok(rel) => rel.to_string_lossy().replace('\\', "/"),
        Err(_) => p.to_string_lossy().replace('\\', "/"),
    }
}

/// JSON equality with a tolerance of 1e-4 for numbers.
fn json_close(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    use serde_json::Value::*;
    match (a, b) {
        (Number(x), Number(y)) => (x.as_f64().unwrap_or(0.0) - y.as_f64().unwrap_or(0.0)).abs() < 1e-4,
        (Array(x), Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| json_close(p, q)),
        (Object(x), Object(y)) => x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| json_close(v, w))),
        _ => a == b,
    }
}

fn sorted_bones(m: &Model) -> Vec<serde_json::Value> {
    let v = blockforge::export::geo::to_json(m);
    let mut b = v["minecraft:geometry"][0]["bones"].as_array().cloned().unwrap_or_default();
    b.sort_by_key(|x| x["name"].as_str().unwrap_or("").to_string());
    b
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
            let opts = build::BuildOpts { out, assets, modid, gl5: matches!(target, Target::Gl5) };
            for p in build::write_all(&m, &input, &opts)? {
                println!("geschrieben: {}", p.display());
            }
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Bbmodel { input, out } => {
            let m = load(&input)?;
            let tex = texture::for_model(&m, base_dir(&input))?;
            let v = blockforge::export::bbmodel::to_json(&m, &tex)?;
            let path = out.unwrap_or_else(|| base_dir(&input).join(format!("{}.bbmodel", m.name)));
            write_file(&path, &serde_json::to_string(&v)?)?;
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
        Cmd::Check { input, json, profile } => {
            let m = load(&input)?;
            let mut diags = validate::check(&m);
            match profile.as_deref() {
                None => {}
                Some("umr") => {
                    // contrast only makes sense on a real texture, not on blockforge's placeholder colours
                    let tex = match &m.look.file {
                        Some(_) => texture::for_model(&m, base_dir(&input)).ok(),
                        None if m.look.cube_paint.is_empty() && m.look.bone_colors.is_empty() => None,
                        None => Some(texture::generate(&m)),
                    };
                    diags.extend(validate::umr::check(&m, tex.as_ref()));
                }
                Some(p) => anyhow::bail!("Profil «{p}» unbekannt (erlaubt: umr)"),
            }
            let errors = diags.iter().filter(|d| d.level == validate::Level::Error).count();
            if json {
                let list: Vec<serde_json::Value> = diags.iter().map(|x| serde_json::json!({
                    "level": if x.level == validate::Level::Error { "error" } else { "warning" },
                    "code": x.code, "line": x.line, "message": x.msg
                })).collect();
                println!("{}", serde_json::to_string_pretty(&serde_json::json!({
                    "errors": errors, "warnings": diags.len() - errors, "diagnostics": list
                }))?);
            } else {
                for d in &diags {
                    println!("{d}");
                }
                println!("{} Fehler, {} Warnungen", errors, diags.len() - errors);
            }
            Ok(if errors > 0 { ExitCode::from(1) } else { ExitCode::SUCCESS })
        }
        Cmd::Info { input, json } => {
            let m = load(&input)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&mcp::info_json(&m))?);
            } else {
                info(&m);
            }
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
        Cmd::New { template, name, out, force } => {
            let Some(t) = template else {
                println!("Vorlagen:");
                for (n, d, _) in blockforge::templates::TEMPLATES {
                    println!("  {n:<10} {d}");
                }
                println!("\nBeispiel: blockforge new quadruped wolf");
                return Ok(ExitCode::SUCCESS);
            };
            let name = name.unwrap_or_else(|| t.clone());
            let text = blockforge::templates::instantiate(&t, &name)
                .ok_or_else(|| anyhow::anyhow!("Vorlage «{t}» gibt es nicht. Liste: blockforge new"))?;
            blockforge::compile(&text)?; // name check etc.
            let out = out.unwrap_or_else(|| PathBuf::from(format!("{name}.bf")));
            if out.exists() && !force {
                anyhow::bail!("{} gibt es schon. Mit --force überschreiben.", out.display());
            }
            write_file(&out, &text)?;
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Import { input, out, anim: anim_file, texture: tex_file, force } => {
            let r = import_files(&input, anim_file, tex_file)?;
            let out = out.unwrap_or_else(|| base_dir(&input).join(format!("{}.bf", r.model.name)));
            if out.exists() && !force {
                anyhow::bail!("{} gibt es schon. Mit --force überschreiben oder -o anderen Namen wählen.", out.display());
            }
            let tex_rel = r.texture.as_ref().map(|t| relative_to(t, base_dir(&out)));
            let text = blockforge::import::to_bf(&r.model, tex_rel.as_deref(), &r.notes)?;
            write_file(&out, &text)?;
            for n in &r.notes {
                eprintln!("Hinweis: {n}");
            }
            // proof: the .bf compiles to the same geometry
            let back = blockforge::compile(&text)?;
            // bone order may change (parents first); numbers may differ in the 6th decimal
            let same = json_close(
                &serde_json::Value::Array(sorted_bones(&back)),
                &serde_json::Value::Array(sorted_bones(&r.model)),
            ) && json_close(&blockforge::anim::to_json(&back), &blockforge::anim::to_json(&r.model));
            println!("{}", if same { "Kontrolle: .bf ergibt dieselbe Geometrie ✓" } else { "Kontrolle: Geometrie weicht ab – bitte melden" });
            Ok(if same { ExitCode::SUCCESS } else { ExitCode::from(1) })
        }
        Cmd::Mcp { root } => {
            let root = match root {
                Some(r) => r,
                None => std::env::current_dir()?,
            };
            mcp::run(&root)?;
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Serve { input, port, lan } => {
            web::serve(&input, port, lan)?;
            Ok(ExitCode::SUCCESS)
        }
        Cmd::Render { input, out, view, pose: pose_args, size, anim: anim_name, time, flat, uv_test, focus, frames, compare } => {
            let m = load(&input)?;
            let extra = render::parse_pose(&pose_args).map_err(anyhow::Error::msg)?;
            let size = size.clamp(32, 2048);
            let tex_for = |m: &Model, input: &std::path::Path| -> anyhow::Result<Option<texture::Texture>> {
                Ok(if flat {
                    None
                } else if uv_test {
                    Some(texture::debug(m))
                } else {
                    Some(texture::for_model(m, base_dir(input))?)
                })
            };
            let tex = tex_for(&m, &input)?;
            let old = match &compare {
                Some(p) => {
                    let om = load(p)?;
                    let ot = tex_for(&om, p)?;
                    Some((om, ot))
                }
                None => None,
            };
            let opts = render::PreviewOpts {
                view: &view,
                anim: anim_name.as_deref(),
                time,
                frames: frames.unwrap_or(0),
                extra: &extra,
                focus: focus.as_deref(),
                size,
            };
            let before = old.as_ref().map(|(om, ot)| render::Shot { model: om, tex: ot.as_ref() });
            let (img, legend) = render::preview(render::Shot { model: &m, tex: tex.as_ref() }, before, &opts).map_err(anyhow::Error::msg)?;
            if !legend.is_empty() && (compare.is_some() || frames.is_some() || focus.is_some()) {
                println!("{legend}");
            }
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
