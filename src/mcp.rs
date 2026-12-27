//! MCP server over stdio (`blockforge mcp`). JSON-RPC 2.0, one message per line.
//! Handshake as in MCP 2024-11-05 … 2025-11-25 (`initialize`); results also carry
//! `resultType: "complete"` for newer clients. Tool errors are returned with `isError: true`
//! so the model can read and fix them.
//!
//! Safety: every file path must lie inside `root` (lexically, after resolving `..`).
//! Nothing is sent anywhere; the server only reads and writes local files.

use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

use serde_json::{json, Map, Value};

use crate::model::Model;
use crate::sandbox::{normalize, real_path, within};
use crate::render::{self, BonePose, Pose};
use crate::{build, texture, validate};

const VERSIONS: &[&str] = &["2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
const README: &str = include_str!("../README.md");
const WERKSTATT: [&str; 28] = [
    "render", "bake-ao", "repack", "paint", "merge", "pack", "gltf", "obj", "compare", "carve", "vox", "anim", "java", "convert", "edit", "optimize", "tex", "import", "web", "bbmodel",
    "bau", "terrain", "mesh", "icon", "sprite", "hitbox", "addon", "check",
];

/// syntax topics: (name, README heading it starts at)
const TOPICS: &[(&str, &str)] = &[
    ("sprache", "## Sprache `.bf`"),
    ("texturen", "## Texturen"),
    ("animationen", "## Animationen"),
    ("pruefregeln", "## Prüfregeln (`check`)"),
    ("befehle", "## Befehle"),
    ("alles", "# blockforge"),
];

/// One `## ` chapter of the README.
fn section(topic: &str) -> String {
    let head = TOPICS.iter().find(|t| t.0 == topic).map(|t| t.1).unwrap_or("");
    let Some(start) = README.find(head) else { return README.to_string() };
    let rest = &README[start + head.len()..];
    let end = rest.find("\n## ").map(|e| start + head.len() + e).unwrap_or(README.len());
    README[start..end].trim_end().to_string()
}

/// Read by the client at start-up; long texts live in `spec`.
const INSTRUCTIONS: &str = "blockforge baut Minecraft-GeckoLib-Modelle aus .bf-Textdateien. \
Ablauf: zuerst `syntax` lesen, für einen schnellen Start eine Vorlage über `template` holen, \
dann .bf schreiben (eigene Datei-Werkzeuge oder `source`), mit `check` prüfen (Warnungen nennen Zeile und Abhilfe), \
mit `preview` ansehen: `focus` für Details wie das Gesicht, `anim` + `frames` für ganze Bewegungen, \
`compare_file`/`compare_source` für vorher/nachher. Am Ende `build`. Für alles Weitere (Studio-Render, AO backen, UVs neu packen, Materialien malen, \
Teile zusammenbauen, Spielpaket, glTF/OBJ, Java-Block/Item, Umwandeln, Bearbeiten, Optimieren, Farbvarianten, \
Bildvergleich, Schnitzen aus Ansichten, .vox, Animationen spiegeln/erzeugen; Eingaben auch .bbmodel und Java-Modelle) \
zuerst `spec` lesen (ohne topic: Kurzfassung, dann nur das passende Kapitel), dann `werkstatt` aufrufen, am besten mit `steps` mehrere Befehle auf einmal. \
Bauwerke, Strukturen und Landschaften: `spec` topic bau oder terrain, dann `werkstatt` mit bau bzw. terrain. Koordinaten wie Blockbench: Pixel, Y oben, front = -z, rechte Seite des Mobs = +x.";

pub fn run(root: &Path) -> anyhow::Result<()> {
    let root = normalize(&std::path::absolute(root)?);
    eprintln!("blockforge mcp: Wurzelordner {}", root.display());
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle(&root, &msg),
            Err(e) => Some(json!({"jsonrpc": "2.0", "id": null, "error": {"code": -32700, "message": format!("Parse error: {e}")}})),
        };
        if let Some(r) = reply {
            writeln!(out, "{}", serde_json::to_string(&r)?)?;
            out.flush()?;
        }
    }
    Ok(())
}

fn handle(root: &Path, msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(|m| m.as_str()).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(json!({}));
    // notifications (no id) get no answer
    let id = id?;
    let result = match method {
        "initialize" => {
            let asked = params.get("protocolVersion").and_then(|v| v.as_str()).unwrap_or(VERSIONS[0]);
            let version = if VERSIONS.contains(&asked) { asked } else { VERSIONS[0] };
            Ok(json!({
                "protocolVersion": version,
                "capabilities": { "tools": { "listChanged": false } },
                "serverInfo": { "name": "blockforge", "version": env!("CARGO_PKG_VERSION") },
                "instructions": INSTRUCTIONS
            }))
        }
        "ping" => Ok(json!({})),
        "tools/list" => Ok(json!({ "tools": tools() })),
        "tools/call" => {
            let name = params.get("name").and_then(|n| n.as_str()).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(json!({}));
            match name {
                "syntax" | "template" | "check" | "info" | "preview" | "build" | "spec" | "werkstatt" => Ok(call(root, name, &args)),
                _ => Err((-32602, format!("Unbekanntes Werkzeug «{name}»"))),
            }
        }
        _ => Err((-32601, format!("Methode «{method}» wird nicht unterstützt"))),
    };
    Some(match result {
        Ok(r) => json!({"jsonrpc": "2.0", "id": id, "result": r}),
        Err((code, message)) => json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}),
    })
}

fn tools() -> Value {
    let src = json!({
        "file": { "type": "string", "description": "Pfad zu .bf oder .geo.json (relativ zum Wurzelordner oder absolut darin)" },
        "source": { "type": "string", "description": "Alternativ: .bf-Inhalt direkt als Text, ohne Datei" }
    });
    let mut preview_props = src.as_object().unwrap().clone();
    for (k, v) in [
        ("view", json!({"type": "string", "enum": ["sheet", "front", "side", "top", "iso"], "description": "sheet = 2x2 vorne/Seite/oben/schräg (Standard)"})),
        ("anim", json!({"type": "string", "description": "Name einer Animation aus der .bf"})),
        ("time", json!({"type": "number", "description": "Zeitpunkt in Sekunden für anim"})),
        ("pose", json!({"type": "object", "description": "Zusätzliche Rotation pro Bone in Grad, z. B. {\"right_arm\": [90,0,0]}", "additionalProperties": {"type": "array", "items": {"type": "number"}, "minItems": 3, "maxItems": 3}})),
        ("texture", json!({"type": "string", "enum": ["texture", "uvtest", "flat"], "description": "texture (Standard), uvtest = Testmuster R L O U V H, flat = Farbe pro Bone"})),
        ("size", json!({"type": "integer", "minimum": 64, "maximum": 1024, "description": "Pixel pro Ansicht (Standard 256)"})),
        ("focus", json!({"type": "string", "description": "Nahansicht: Kamera auf diesen Bone und alles, was daran hängt, z. B. head für Augen und Schnauze"})),
        ("frames", json!({"type": "integer", "minimum": 2, "maximum": 12, "description": "Filmstreifen: so viele gleichmässig verteilte Zeitpunkte von anim in einem Bild, alle mit derselben Kamera"})),
        ("compare_file", json!({"type": "string", "description": "Vorher-nachher: ältere Fassung als Datei, erscheint links bzw. oben"})),
        ("compare_source", json!({"type": "string", "description": "Vorher-nachher: ältere Fassung als .bf-Text"})),
    ] {
        preview_props.insert(k.into(), v);
    }
    json!([
        {
            "name": "syntax",
            "description": "Anleitung zur .bf-Sprache. Ohne topic: alles fürs Modellieren (Sprache, Texturen, Animationen, Prüfregeln). Vor dem ersten Modell lesen; danach gezielt ein topic nachschlagen.",
            "inputSchema": { "type": "object", "properties": {
                "topic": { "type": "string", "enum": TOPICS.iter().map(|t| t.0).collect::<Vec<_>>(), "description": "Nur dieses Kapitel: sprache, texturen, animationen, pruefregeln, befehle (Kommandozeile) oder alles (ganzes README)" }
            } },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "template",
            "description": "Fertige .bf-Vorlagen als Ausgangspunkt (Zweibeiner, Vierbeiner, Flieger, Spinne, Schleim). Ohne name: Liste. Mit name: der .bf-Text, auf Wunsch mit eigenem Modellnamen (model).",
            "inputSchema": { "type": "object", "properties": {
                "name": { "type": "string", "enum": crate::templates::TEMPLATES.iter().map(|t| t.0).collect::<Vec<_>>() },
                "model": { "type": "string", "description": "Modellname für die Zeile `model …`" }
            } },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "check",
            "description": "Prüft ein Modell auf Fehler und Warnungen (Namen, Gelenke, Würfel im falschen Bone, links/rechts, UV, Animationen).",
            "inputSchema": { "type": "object", "properties": src },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "info",
            "description": "Bone-Baum mit Pivots, Würfeln (from/to/uv), Texturgrösse und Animationen als JSON.",
            "inputSchema": { "type": "object", "properties": src },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "preview",
            "description": "Rendert das Modell als PNG-Bild (mit Textur, Pose oder Animationszeit) und liefert dazu die Prüfergebnisse.",
            "inputSchema": { "type": "object", "properties": preview_props },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "build",
            "description": "Schreibt .geo.json, .animation.json und die Textur-PNG. Bricht bei Fehlern ab, bei Warnungen nur ohne force.",
            "inputSchema": {
                "type": "object",
                "required": ["file"],
                "properties": {
                    "file": { "type": "string", "description": ".bf-Datei im Wurzelordner" },
                    "out": { "type": "string", "description": "Genauer Pfad der .geo.json (Rest daneben)" },
                    "assets": { "type": "string", "description": "Mod-Ressourcenordner, z. B. src/main/resources (braucht modid)" },
                    "modid": { "type": "string" },
                    "gl5": { "type": "boolean", "description": "GeckoLib-5-Ordner statt GeckoLib 4" },
                    "force": { "type": "boolean", "description": "Trotz Warnungen schreiben" }
                }
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false }
        },
        {
            "name": "spec",
            "description": "Anleitung für alles: Modelle, Bauwerke, Landschaften, Texturen, Animationen, Export, Add-ons. Ohne topic eine Kurzfassung mit Kapitelliste; mit topic nur dieses Kapitel (spart Tokens).",
            "inputSchema": { "type": "object", "properties": {
                "topic": { "type": "string", "enum": crate::spec::TOPICS.iter().map(|t| t.0).chain(["alles"]).collect::<Vec<_>>() }
            } },
            "annotations": { "readOnlyHint": true }
        },
        {
            "name": "werkstatt",
            "description": "Führt einen Werkstatt-Befehl aus, genau wie auf der Kommandozeile (siehe spec). Alle Pfade müssen im Wurzelordner liegen. Bei render wird das Bild mitgeliefert.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "steps": { "type": "array", "maxItems": 40, "items": { "type": "string" }, "description": "Mehrere Befehle in einem Aufruf, je eine Zeile wie auf der Kommandozeile, z. B. [\"check wolf.bf --summary\", \"render wolf.bf --view sheet -o w1.png\"]. Bricht beim ersten Fehler ab. Spart Aufrufe, bevorzugt benutzen." },
                    "command": { "type": "string", "enum": WERKSTATT },
                    "args": { "type": "array", "items": { "type": "string" }, "description": "Argumente wie auf der Kommandozeile, z. B. [\"drache.geo.json\", \"--view\", \"sheet\", \"-o\", \"bild.png\"]" }
                }
            },
            "annotations": { "readOnlyHint": false, "destructiveHint": false }
        }
    ])
}

fn text(s: impl Into<String>) -> Value {
    json!({ "type": "text", "text": s.into() })
}

fn ok(content: Vec<Value>, structured: Option<Value>) -> Value {
    let mut r = json!({ "resultType": "complete", "content": content, "isError": false });
    if let Some(s) = structured {
        r["structuredContent"] = s;
    }
    r
}

fn fail(msg: impl Into<String>) -> Value {
    json!({ "resultType": "complete", "content": [text(msg)], "isError": true })
}

fn call(root: &Path, name: &str, args: &Value) -> Value {
    match call_inner(root, name, args) {
        Ok(v) => v,
        Err(e) => fail(format!("{e:#}")),
    }
}

/// Resolves a user path against `root` and refuses anything outside it.
fn inside(root: &Path, p: &str) -> anyhow::Result<PathBuf> {
    let raw = Path::new(p);
    let full = normalize(&if raw.is_absolute() { raw.to_path_buf() } else { root.join(raw) });
    // second check on the real location, so a symlink inside the folder cannot lead out of it
    let real_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    if within(&full, root) && within(&real_path(&full), &real_root) {
        Ok(full)
    } else {
        anyhow::bail!("Pfad {} liegt ausserhalb des erlaubten Ordners {}", full.display(), root.display())
    }
}

/// A `texture … file …` must not reach outside the folder either.
fn texture_inside(root: &Path, m: &Model, dir: &Path) -> anyhow::Result<()> {
    if let Some(f) = &m.look.file {
        inside(root, &dir.join(f).to_string_lossy()).map_err(|e| anyhow::anyhow!("Textur: {e}"))?;
    }
    Ok(())
}

/// Model plus the folder that relative texture files are resolved against.
fn model(root: &Path, args: &Value) -> anyhow::Result<(Model, PathBuf, Option<PathBuf>)> {
    match (args.get("file").and_then(|f| f.as_str()), args.get("source").and_then(|s| s.as_str())) {
        (Some(f), _) => {
            let p = inside(root, f)?;
            let m = crate::load(&p)?;
            let dir = p.parent().unwrap_or(root).to_path_buf();
            texture_inside(root, &m, &dir)?;
            Ok((m, dir, Some(p)))
        }
        (None, Some(s)) => {
            let m = crate::compile(s)?;
            texture_inside(root, &m, root)?;
            Ok((m, root.to_path_buf(), None))
        }
        (None, None) => anyhow::bail!("file oder source angeben"),
    }
}

pub fn diags_json(m: &Model) -> (Value, String) {
    let d = validate::check(m);
    let list: Vec<Value> = d
        .iter()
        .map(|x| {
            json!({
                "level": if x.level == validate::Level::Error { "error" } else { "warning" },
                "code": x.code,
                "line": x.line,
                "message": x.msg
            })
        })
        .collect();
    let errors = d.iter().filter(|x| x.level == validate::Level::Error).count();
    let mut s = format!("{} Fehler, {} Warnungen", errors, d.len() - errors);
    for x in &d {
        s.push('\n');
        s.push_str(&x.to_string());
    }
    (json!({ "errors": errors, "warnings": d.len() - errors, "diagnostics": list }), s)
}

fn call_inner(root: &Path, name: &str, args: &Value) -> anyhow::Result<Value> {
    match name {
        "syntax" => {
            let topic = args.get("topic").and_then(|t| t.as_str()).unwrap_or("modell");
            let body = match topic {
                "alles" => README.to_string(),
                "modell" => ["sprache", "texturen", "animationen", "pruefregeln"].iter().map(|t| section(t)).collect::<Vec<_>>().join("\n"),
                t if TOPICS.iter().any(|x| x.0 == t) => section(t),
                t => anyhow::bail!("topic «{t}» gibt es nicht. Erlaubt: {}", TOPICS.iter().map(|x| x.0).collect::<Vec<_>>().join(", ")),
            };
            let more = if topic == "modell" { "\n\nWeitere Kapitel mit topic: befehle (Kommandozeile), alles (ganzes README). Vorlagen: Werkzeug template." } else { "" };
            Ok(ok(vec![text(format!("{body}{more}"))], None))
        }
        "template" => match args.get("name").and_then(|n| n.as_str()) {
            None => {
                let list: Vec<String> = crate::templates::TEMPLATES.iter().map(|t| format!("- {}: {}", t.0, t.1)).collect();
                Ok(ok(vec![text(format!("Vorlagen (mit name abrufen):\n{}", list.join("\n")))], None))
            }
            Some(n) => {
                let model = args.get("model").and_then(|m| m.as_str()).unwrap_or(n);
                let src = crate::templates::instantiate(n, model).ok_or_else(|| {
                    anyhow::anyhow!("Vorlage «{n}» gibt es nicht. Erlaubt: {}", crate::templates::TEMPLATES.iter().map(|t| t.0).collect::<Vec<_>>().join(", "))
                })?;
                Ok(ok(vec![text(src)], None))
            }
        },
        "check" => {
            let (m, _, _) = model(root, args)?;
            let (j, s) = diags_json(&m);
            Ok(ok(vec![text(s)], Some(j)))
        }
        "info" => {
            let (m, _, _) = model(root, args)?;
            let j = info_json(&m);
            Ok(ok(vec![text(serde_json::to_string_pretty(&j)?)], Some(j)))
        }
        "preview" => {
            let (m, dir, _) = model(root, args)?;
            let mut extra = Pose::new();
            if let Some(Value::Object(p)) = args.get("pose") {
                for (bone, v) in p {
                    let r: Vec<f64> = v.as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).collect()).unwrap_or_default();
                    if r.len() != 3 {
                        anyhow::bail!("Pose «{bone}»: genau drei Zahlen [x, y, z]");
                    }
                    let e = extra.entry(bone.clone()).or_insert_with(BonePose::default);
                    for i in 0..3 {
                        e.rot[i] += r[i];
                    }
                }
            }
            let mode = args.get("texture").and_then(|t| t.as_str()).unwrap_or("texture");
            let tex_for = |m: &Model, dir: &Path| -> anyhow::Result<Option<texture::Texture>> {
                Ok(match mode {
                    "flat" => None,
                    "uvtest" => Some(texture::debug(m)),
                    _ => Some(texture::for_model(m, dir)?),
                })
            };
            let tex = tex_for(&m, &dir)?;
            let cmp_args = match (args.get("compare_file").and_then(|f| f.as_str()), args.get("compare_source").and_then(|s| s.as_str())) {
                (Some(f), _) => Some(json!({ "file": f })),
                (None, Some(s)) => Some(json!({ "source": s })),
                _ => None,
            };
            let old = match cmp_args {
                Some(a) => {
                    let (om, odir, _) = model(root, &a).map_err(|e| anyhow::anyhow!("Vergleichsfassung: {e:#}"))?;
                    let ot = tex_for(&om, &odir)?;
                    Some((om, ot))
                }
                None => None,
            };
            let size = args.get("size").and_then(|s| s.as_u64()).unwrap_or(256).clamp(64, 1024) as u32;
            let view = args.get("view").and_then(|v| v.as_str()).unwrap_or("sheet");
            let opts = render::PreviewOpts {
                view,
                anim: args.get("anim").and_then(|a| a.as_str()),
                time: args.get("time").and_then(|t| t.as_f64()).unwrap_or(0.0),
                frames: args.get("frames").and_then(|f| f.as_u64()).unwrap_or(0) as u32,
                extra: &extra,
                focus: args.get("focus").and_then(|f| f.as_str()),
                size,
            };
            let before = old.as_ref().map(|(om, ot)| render::Shot { model: om, tex: ot.as_ref() });
            let (img, legend) =
                render::preview(render::Shot { model: &m, tex: tex.as_ref() }, before, &opts).map_err(anyhow::Error::msg)?;
            let png = render::encode_png(&img)?;
            let (j, s) = diags_json(&m);
            let legend = if legend.is_empty() { String::new() } else { format!("{legend}\n") };
            Ok(ok(
                vec![
                    json!({ "type": "image", "data": texture::to_base64(&png), "mimeType": "image/png" }),
                    text(format!("{legend}{s}")),
                ],
                Some(j),
            ))
        }
        "build" => {
            let f = args.get("file").and_then(|f| f.as_str()).ok_or_else(|| anyhow::anyhow!("file fehlt"))?;
            let input = inside(root, f)?;
            let m = crate::load(&input)?;
            let d = validate::check(&m);
            let force = args.get("force").and_then(|x| x.as_bool()).unwrap_or(false);
            if validate::has_errors(&d) || (!d.is_empty() && !force) {
                let (_, s) = diags_json(&m);
                return Ok(fail(format!("Nicht gebaut. {s}\nFehler beheben, bei reinen Warnungen force: true setzen.")));
            }
            let opt_path = |k: &str| -> anyhow::Result<Option<PathBuf>> {
                args.get(k).and_then(|x| x.as_str()).map(|p| inside(root, p)).transpose()
            };
            let opts = build::BuildOpts {
                out: opt_path("out")?,
                assets: opt_path("assets")?,
                modid: args.get("modid").and_then(|x| x.as_str()).map(String::from),
                gl5: args.get("gl5").and_then(|x| x.as_bool()).unwrap_or(false),
            };
            if opts.assets.is_some() && opts.modid.is_none() {
                anyhow::bail!("assets braucht auch modid");
            }
            // also the planned outputs must stay inside the root
            let plan = build::plan(&m, &input, &opts);
            for p in [Some(&plan.geo), plan.animation.as_ref(), plan.texture.as_ref()].into_iter().flatten() {
                inside(root, &p.to_string_lossy())?;
            }
            let written = build::write_all(&m, &input, &opts)?;
            let list: Vec<String> = written.iter().map(|p| p.display().to_string()).collect();
            Ok(ok(vec![text(format!("Geschrieben:\n{}", list.join("\n")))], Some(json!({ "written": list }))))
        }
        "spec" => Ok(match args.get("topic").and_then(|t| t.as_str()) {
            None => ok(vec![text(crate::spec::core())], None),
            Some(t) => match crate::spec::topic(t) {
                Some(s) => ok(vec![text(s)], None),
                None => fail(format!("Kapitel «{t}» gibt es nicht")),
            },
        }),
        "werkstatt" => werkstatt(root, args),
        _ => anyhow::bail!("Unbekanntes Werkzeug"),
    }
}

/// Strips `name=` prefixes and `@crop` / `:flip` suffixes so the path part can be checked.
fn path_part(a: &str) -> &str {
    let a = match a.split_once('=') {
        Some((k, v)) if !k.contains('/') && !k.contains('\\') => v,
        _ => a,
    };
    let a = a.split('@').next().unwrap_or(a);
    match a.rsplit_once(':') {
        Some((p, f)) if ["flipx", "flipy", "rot180"].contains(&f) => p,
        _ => a,
    }
}

/// Several commands in one call: stops at the first failure, keeps at most the last four pictures.
fn werkstatt(root: &Path, args: &Value) -> anyhow::Result<Value> {
    let Some(steps) = args.get("steps").and_then(|s| s.as_array()) else { return werkstatt_one(root, args) };
    anyhow::ensure!(!steps.is_empty() && steps.len() <= 40, "steps: 1 bis 40 Befehle");
    let (mut images, mut log, mut bad) = (Vec::new(), String::new(), false);
    for (i, s) in steps.iter().enumerate() {
        // a step may be a command line in one string
        let s = match s.as_str() {
            Some(l) => {
                let w = crate::addon::words(l)?;
                json!({ "command": w.first(), "args": w.get(1..).unwrap_or(&[]) })
            }
            None => s.clone(),
        };
        log.push_str(&format!("[{}/{}] {}\n", i + 1, steps.len(), s["command"].as_str().unwrap_or("?")));
        let r = werkstatt_one(root, &s).unwrap_or_else(|e| fail(format!("{e:#}")));
        for c in r["content"].as_array().into_iter().flatten() {
            match c["text"].as_str() {
                Some(t) => log.push_str(&format!("{}\n", t.trim_end())),
                None => images.push(c.clone()),
            }
        }
        if r["isError"] == json!(true) {
            bad = true;
            log.push_str(&format!("Abgebrochen bei Schritt {}.\n", i + 1));
            break;
        }
    }
    let mut content = images.split_off(images.len().saturating_sub(4));
    content.push(text(log));
    let mut r = ok(content, None);
    r["isError"] = json!(bad);
    Ok(r)
}

fn werkstatt_one(root: &Path, args: &Value) -> anyhow::Result<Value> {
    let cmd = args.get("command").and_then(|c| c.as_str()).unwrap_or("");
    if !WERKSTATT.contains(&cmd) {
        anyhow::bail!("command muss eines von {} sein", WERKSTATT.join(", "));
    }
    let list: Vec<String> = match args.get("args") {
        Some(Value::Array(a)) => a.iter().map(|x| x.as_str().map(String::from).unwrap_or_else(|| x.to_string())).collect(),
        _ => Vec::new(),
    };
    // every argument that looks like a path must stay inside the root
    let mut out_png: Option<PathBuf> = None;
    for (i, a) in list.iter().enumerate() {
        if a.starts_with('-') && !a.starts_with("--") && a.len() > 2 && a[1..].parse::<f64>().is_ok() {
            continue; // negative number
        }
        let a = match a.split_once('=') {
            Some((flag, v)) if flag.starts_with("--") => v,
            _ if a.starts_with('-') => continue,
            _ => a.as_str(),
        };
        let p = path_part(a);
        let looks = p.contains('/') || p.contains('\\') || p.contains("..") || Path::new(p).is_absolute() || Path::new(p).extension().is_some_and(|e| { let e = e.to_string_lossy(); e.len() <= 5 && e.chars().all(|c| c.is_ascii_alphanumeric()) && e.chars().any(|c| c.is_ascii_alphabetic()) });
        if looks && !p.is_empty() {
            let full = inside(root, p)?;
            let prev = if i > 0 { list[i - 1].as_str() } else { "" };
            let is_out = (["render", "icon"].contains(&cmd) && (prev == "-o" || prev == "--out")) || (cmd == "bau" && list.first().is_some_and(|a| a == "render") && (prev == "-o" || prev == "--out")) || (cmd == "terrain" && prev == "--render") || (cmd == "convert" && i > 0 && !prev.starts_with('-'));
            if is_out && p.ends_with(".png") {
                out_png = Some(full);
            }
        }
    }
    let exe = std::env::current_exe()?;
        // the child enforces the same root for every file it touches (linked textures, parents, …)
    let real_root = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_path_buf());
    let res = std::process::Command::new(exe)
        .arg(cmd)
        .args(&list)
        .current_dir(root)
        .env(crate::sandbox::ENV, &real_root)
        .output()?;
    let mut s = String::from_utf8_lossy(&res.stdout).into_owned();
    let e = String::from_utf8_lossy(&res.stderr);
    if !e.trim().is_empty() {
        s.push_str(&e);
    }
    if !res.status.success() {
        return Ok(fail(if s.trim().is_empty() { format!("{cmd} fehlgeschlagen") } else { s }));
    }
    let mut content = Vec::new();
    if let Some(p) = out_png
        && let Ok(bytes) = std::fs::read(&p)
        && bytes.len() < 8 << 20
    {
        content.push(json!({ "type": "image", "data": texture::to_base64(&bytes), "mimeType": "image/png" }));
    }
    content.push(text(if s.trim().is_empty() { "ok".to_string() } else { s }));
    Ok(ok(content, None))
}

pub fn info_json(m: &Model) -> Value {
    let bones: Vec<Value> = m
        .bones
        .iter()
        .map(|b| {
            json!({
                "name": b.name,
                "parent": b.parent,
                "pivot": b.pivot,
                "rotation": b.rotation,
                "cubes": b.cubes.iter().map(|c| {
                    let mut o = Map::new();
                    o.insert("name".into(), json!(c.name));
                    o.insert("from".into(), json!(c.from));
                    o.insert("to".into(), json!(c.to()));
                    if c.is_rotated() { o.insert("rotation".into(), json!(c.rotation)); }
                    if let crate::model::Uv::Box(uv) = c.uv { o.insert("uv".into(), json!(uv)); }
                    if c.mirror { o.insert("mirror".into(), json!(true)); }
                    Value::Object(o)
                }).collect::<Vec<_>>()
            })
        })
        .collect();
    json!({
        "name": m.name,
        "texture": [m.tex_w, m.tex_h],
        "texture_file": m.look.file,
        "bones": bones,
        "animations": m.animations.iter().map(|a| json!({
            "name": a.name,
            "length": a.length,
            "loop": format!("{:?}", a.loop_mode).to_lowercase(),
            "bones": a.tracks.iter().map(|t| format!("{}.{}", t.bone, t.channel.json_key())).collect::<Vec<_>>()
        })).collect::<Vec<_>>()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root() -> PathBuf {
        normalize(&std::path::absolute(env!("CARGO_MANIFEST_DIR")).unwrap())
    }

    fn rpc(method: &str, params: Value) -> Value {
        handle(&root(), &json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})).unwrap()
    }

    #[test]
    fn handshake_and_list() {
        let r = rpc("initialize", json!({"protocolVersion": "2025-06-18", "capabilities": {}, "clientInfo": {"name": "t", "version": "1"}}));
        assert_eq!(r["result"]["protocolVersion"], "2025-06-18");
        assert_eq!(r["result"]["serverInfo"]["name"], "blockforge");
        let r = rpc("initialize", json!({"protocolVersion": "1999-01-01"}));
        assert_eq!(r["result"]["protocolVersion"], VERSIONS[0]);
        let names: Vec<String> = rpc("tools/list", json!({}))["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap().to_string())
            .collect();
        assert_eq!(names, ["syntax", "template", "check", "info", "preview", "build", "spec", "werkstatt"]);
        // notification: no reply
        assert!(handle(&root(), &json!({"jsonrpc": "2.0", "method": "notifications/initialized"})).is_none());
        assert_eq!(rpc("nope", json!({}))["error"]["code"], -32601);
    }

    #[test]
    fn syntax_topics_and_templates() {
        let text = |r: Value| r["result"]["content"][0]["text"].as_str().unwrap().to_string();
        let all = text(rpc("tools/call", json!({"name": "syntax", "arguments": {}})));
        assert!(all.contains("## Sprache") && all.contains("## Prüfregeln") && !all.contains("## Installation"));
        let anim = text(rpc("tools/call", json!({"name": "syntax", "arguments": {"topic": "animationen"}})));
        assert!(anim.starts_with("## Animationen") && !anim.contains("## Texturen"));
        assert_eq!(rpc("tools/call", json!({"name": "syntax", "arguments": {"topic": "nope"}}))["result"]["isError"], true);
        assert!(text(rpc("tools/call", json!({"name": "template", "arguments": {}}))).contains("quadruped"));
        let src = text(rpc("tools/call", json!({"name": "template", "arguments": {"name": "quadruped", "model": "wolf"}})));
        assert!(src.contains("model wolf"));
        assert!(crate::compile(&src).is_ok());
    }

    #[test]
    fn spec_chapters() {
        let r = rpc("tools/call", json!({"name": "spec", "arguments": {"topic": "bau"}}));
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("roof x0 y z0"));
        assert_eq!(rpc("tools/call", json!({"name": "spec", "arguments": {"topic": "x"}}))["result"]["isError"], true);
        // a step outside the root is refused before anything runs
        let r = rpc("tools/call", json!({"name": "werkstatt", "arguments": {"steps": ["bau check ../../geheim.bau"]}}));
        assert_eq!(r["result"]["isError"], true);
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("ausserhalb"), "{r}");
    }

    #[test]
    fn preview_returns_png_image() {
        let r = rpc("tools/call", json!({"name": "preview", "arguments": {"file": "examples/test_mob.bf", "anim": "wave", "time": 1.5, "view": "front", "size": 64}}));
        let c = &r["result"]["content"];
        assert_eq!(c[0]["type"], "image");
        assert_eq!(c[0]["mimeType"], "image/png");
        assert!(c[0]["data"].as_str().unwrap().starts_with("iVBORw0KGgo")); // PNG signature
        assert_eq!(r["result"]["isError"], false);
    }

    #[test]
    fn check_from_source_and_errors_are_readable() {
        let r = rpc("tools/call", json!({"name": "check", "arguments": {"source": "bone right_arm pivot -6 0 0\ncube a size 4 4 4 from -8 0 0"}}));
        assert_eq!(r["result"]["structuredContent"]["warnings"], 1);
        assert_eq!(r["result"]["structuredContent"]["diagnostics"][0]["code"], "side-name");
        let r = rpc("tools/call", json!({"name": "check", "arguments": {"source": "cube x"}}));
        assert_eq!(r["result"]["isError"], true);
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("Zeile 1"));
    }

    /// An absolute path outside the repository on this platform.
    const OUTSIDE: &str = if cfg!(windows) { "C:/Windows/x.geo.json" } else { "/etc/x.geo.json" };

    #[test]
    fn texture_file_outside_root_is_refused() {
        let r = rpc("tools/call", json!({"name": "preview", "arguments": {"source": "model t\ntexture 16x16 file ../../outside.png\nbone b\ncube c size 2 2 2 at 0 0 0"}}));
        assert_eq!(r["result"]["isError"], true);
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("ausserhalb"));
    }

    #[cfg(unix)]
    #[test]
    fn symlink_out_of_root_is_refused() {
        let link = root().join("target").join("mcp_test_link");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink("/etc", &link).unwrap();
        let r = rpc("tools/call", json!({"name": "check", "arguments": {"file": "target/mcp_test_link/hostname"}}));
        let _ = std::fs::remove_file(&link);
        assert_eq!(r["result"]["isError"], true);
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("ausserhalb"));
    }

    #[test]
    fn paths_outside_root_are_refused() {
        let r = rpc("tools/call", json!({"name": "check", "arguments": {"file": "../../secret.bf"}}));
        assert_eq!(r["result"]["isError"], true);
        assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("ausserhalb"));
        let r = rpc("tools/call", json!({"name": "build", "arguments": {"file": "examples/test_mob.bf", "out": OUTSIDE}}));
        assert_eq!(r["result"]["isError"], true);
    }

    #[test]
    fn info_lists_bones() {
        let r = rpc("tools/call", json!({"name": "info", "arguments": {"file": "examples/test_mob.bf"}}));
        let s = &r["result"]["structuredContent"];
        assert_eq!(s["bones"].as_array().unwrap().len(), 6);
        assert_eq!(s["animations"].as_array().unwrap().len(), 3);
    }
}
