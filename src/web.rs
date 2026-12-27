//! Browser viewer: `web` writes one self-contained HTML file, `serve` runs a tiny local server
//! that recompiles the `.bf` on every poll, so saved changes show up live.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::Path;

use serde_json::{json, Value};

use crate::model::{Channel, LoopMode, Model};
use crate::render::FACES;
use crate::texture::{self, Texture};
use crate::validate::{self, Diag};

const TEMPLATE: &str = include_str!("viewer.html");

fn tex_json(t: &Texture) -> Value {
    json!({ "w": t.w, "h": t.h, "rgba": texture::to_base64(&t.rgba),
            "emit": if t.emit.is_empty() { Value::Null } else { json!(texture::to_base64(&t.emit)) } })
}

pub fn data_json(m: &Model, diags: &[Diag], tex: Option<&Texture>) -> Value {
    let bones: Vec<Value> = m
        .bones
        .iter()
        .enumerate()
        .map(|(bi, b)| {
            json!({
                "name": b.name,
                "parent": b.parent,
                "pivot": b.pivot,
                "rotation": b.rotation,
                "cubes": b.cubes.iter().map(|c| json!({
                    "from": c.from, "size": c.size, "pivot": c.pivot,
                    "rotation": c.rotation, "inflate": c.inflate,
                    // texel coords per face corner, same face/corner order as the viewer's FACES
                    "uv": FACES.iter().map(|(f, k)| texture::corner_uvs(c, *f, *k)).collect::<Vec<_>>(),
                    "glow": FACES.iter().map(|(f, _)| texture::is_glow(m, bi, c, *f)).collect::<Vec<_>>()
                })).collect::<Vec<_>>()
            })
        })
        .collect();
    let anims: Vec<Value> = m
        .animations
        .iter()
        .map(|a| {
            json!({
                "name": a.name,
                "length": a.length,
                "loop": match a.loop_mode { LoopMode::Loop => "loop", LoopMode::Once => "once", LoopMode::Hold => "hold" },
                "tracks": a.tracks.iter().map(|t| json!({
                    "bone": t.bone,
                    "channel": match t.channel { Channel::Rotation => "rotation", Channel::Position => "position", Channel::Scale => "scale" },
                    "keys": t.keys.iter().map(|k| json!({ "t": k.time, "v": k.value, "ease": k.ease })).collect::<Vec<_>>()
                })).collect::<Vec<_>>()
            })
        })
        .collect();
    json!({
        "name": m.name,
        "uvw": m.tex_w,
        "uvh": m.tex_h,
        "bones": bones,
        "animations": anims,
        "texture": tex.map(tex_json),
        "uvtest": tex_json(&texture::debug(m)),
        "diags": diags.iter().map(|d| d.to_string()).collect::<Vec<_>>()
    })
}

/// What the page shows first.
pub struct Start {
    pub yaw: f64,
    pub pitch: f64,
    pub zoom: f64,
    pub anim: Option<String>,
}

impl Default for Start {
    fn default() -> Self {
        Start { yaw: 35.0, pitch: 20.0, zoom: 1.0, anim: None }
    }
}

fn page(data: &Value, live: bool, start: &Start) -> String {
    let start = json!({ "yaw": start.yaw, "pitch": start.pitch, "zoom": start.zoom, "anim": start.anim }).to_string().replace("</", "<\\/");
    // "</" inside a <script> block would end it early
    let data = data.to_string().replace("</", "<\\/");
    TEMPLATE
        .replacen("/*BF_START*/null", &start, 1)
        .replacen("/*BF_DATA*/null", &data, 1)
        .replacen("/*BF_LIVE*/false", if live { "true" } else { "false" }, 1)
}

pub fn static_page(m: &Model, diags: &[Diag], tex: Option<&Texture>) -> String {
    static_page_with(m, diags, tex, &Start::default())
}

pub fn static_page_with(m: &Model, diags: &[Diag], tex: Option<&Texture>, start: &Start) -> String {
    page(&data_json(m, diags, tex), false, start)
}

fn current(path: &Path) -> Value {
    let load = || -> anyhow::Result<Value> {
        let sc = crate::scene::load(path, None, None)?;
        let d = validate::check(&sc.model);
        Ok(data_json(&sc.model, &d, Some(&sc.tex)))
    };
    load().unwrap_or_else(|e| json!({ "error": format!("{e:#}") }))
}

/// The address other devices in the local network reach this PC on. Connecting a UDP socket
/// sends nothing; it only asks the OS which interface it would route through.
fn lan_ip() -> Option<std::net::IpAddr> {
    let s = std::net::UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    s.connect(("192.168.0.1", 9)).ok()?;
    s.local_addr().ok().map(|a| a.ip()).filter(|ip| !ip.is_loopback() && !ip.is_unspecified())
}

/// The URL as a QR code drawn with half-block characters (two modules per text row), light on
/// dark so it scans in a dark terminal.
fn qr_text(url: &str) -> Option<String> {
    use qrcode::render::unicode::Dense1x2;
    let code = qrcode::QrCode::new(url.as_bytes()).ok()?;
    Some(code.render::<Dense1x2>().dark_color(Dense1x2::Light).light_color(Dense1x2::Dark).quiet_zone(true).build())
}

/// Not embeddable in other pages (clickjacking), no MIME guessing, no outside resources: the
/// viewer only runs its own inline code and asks this server for /model.json.
const SECURITY_HEADERS: &str = "X-Frame-Options: DENY\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\n\
Content-Security-Policy: default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data: blob:; connect-src 'self'; frame-ancestors 'none'; base-uri 'none'; form-action 'none'\r\n";

/// Host header of a request the viewer answers: localhost or a plain IP address (the phone
/// uses the PC's IP). A domain name points to DNS rebinding from a foreign web page.
fn allowed_host(h: &str) -> bool {
    let name = if let Some(rest) = h.strip_prefix('[') {
        match rest.split_once(']') {
            Some((ip, _)) => ip, // [::1]:8765
            None => return false,
        }
    } else {
        h.rsplit_once(':').map_or(h, |(n, _)| n)
    };
    name.eq_ignore_ascii_case("localhost") || name.parse::<std::net::IpAddr>().is_ok()
}

/// Serves the live viewer on 127.0.0.1, or with `lan` on all interfaces so a phone in the same
/// network can open it. Only the viewer page and its model data are served. Runs until Ctrl+C.
pub fn serve(path: &Path, port: u16, lan: bool) -> anyhow::Result<()> {
    let host = if lan { "0.0.0.0" } else { "127.0.0.1" };
    let listener = TcpListener::bind((host, port))
        .map_err(|e| anyhow::anyhow!("Port {port} ist belegt oder gesperrt ({e}). Anderen Port mit --port wählen."))?;
    println!("Live-Ansicht: http://127.0.0.1:{port}/");
    if lan {
        match lan_ip() {
            Some(ip) => {
                let url = format!("http://{ip}:{port}/");
                println!("Auf dem Handy (selbes WLAN): {url}");
                if let Some(qr) = qr_text(&url) {
                    println!("Oder mit der Handy-Kamera scannen:\n{qr}");
                }
            }
            None => println!("Auf dem Handy: http://<IP dieses PCs>:{port}/ (IP mit ipconfig nachsehen)"),
        }
        println!("Fragt Windows nach der Firewall, \"Private Netzwerke\" erlauben.");
    }
    println!("Datei: {} – speichern genügt, der Browser aktualisiert sich. Beenden mit Ctrl+C.", path.display());
    for stream in listener.incoming() {
        let Ok(mut stream) = stream else { continue };
        // Browsers (especially on phones) open idle pre-connections; without a timeout one of
        // them would block this single-threaded loop forever.
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
        let mut first = String::new();
        // a request is a few hundred bytes; cap it so nobody can fill the memory
        let mut reader = BufReader::new((&stream).take(16 * 1024));
        if reader.read_line(&mut first).is_err() {
            continue;
        }
        // drain headers, keep Host
        let (mut line, mut host_ok) = (String::new(), false);
        while reader.read_line(&mut line).map(|n| n > 2).unwrap_or(false) {
            if let Some((k, v)) = line.split_once(':') {
                if k.trim().eq_ignore_ascii_case("host") {
                    host_ok = allowed_host(v.trim());
                }
            }
            line.clear();
        }
        let target = first.split_whitespace().nth(1).unwrap_or("/");
        let (status, ctype, body) = match target {
            // DNS rebinding: a web page under a foreign name must not read the model
            _ if !host_ok => ("403 Forbidden", "text/plain; charset=utf-8", "Nur über localhost oder die IP-Adresse erreichbar".to_string()),
            "/" | "/index.html" => {
                let d = current(path);
                let body = if d.get("error").is_some() {
                    // still show the page; the poll will display the error
                    page(&json!({"name": "Fehler", "bones": [], "animations": [], "texture": null, "uvtest": null, "diags": [d["error"].as_str().unwrap_or("")]}), true, &Start::default())
                } else {
                    page(&d, true, &Start::default())
                };
                ("200 OK", "text/html; charset=utf-8", body)
            }
            "/model.json" => ("200 OK", "application/json; charset=utf-8", current(path).to_string()),
            _ => ("404 Not Found", "text/plain; charset=utf-8", "nicht gefunden".to_string()),
        };
        let head = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {ctype}\r\nContent-Length: {}\r\nCache-Control: no-store\r\n{SECURITY_HEADERS}Connection: close\r\n\r\n",
            body.len()
        );
        let _ = stream.write_all(head.as_bytes()).and_then(|_| stream.write_all(body.as_bytes()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_localhost_and_ip_hosts_are_served() {
        for h in ["127.0.0.1:8765", "localhost:8765", "LOCALHOST", "[::1]:8765", "192.168.1.23:8765"] {
            assert!(allowed_host(h), "{h}");
        }
        for h in ["evil.example:8765", "127.0.0.1.nip.io", "", "[::1"] {
            assert!(!allowed_host(h), "{h}");
        }
    }

    #[test]
    fn page_embeds_model_and_escapes_script_end() {
        let m = crate::compile("model x\nbone b\ncube c size 1 1 1 at 0 0 0\nanim a length 1\nevent 0 </script>").unwrap();
        let html = static_page(&m, &[], None);
        assert!(html.contains("\"name\":\"x\""));
        assert!(!html.contains("/*BF_DATA*/null"));
        assert!(html.contains("const LIVE = false"));
        // the event text is not in the viewer data, but nothing may break the script block
        assert_eq!(html.matches("</script>").count(), 1);
    }

    #[test]
    fn qr_code_for_phone_url_is_square_block_art() {
        let qr = qr_text("http://192.168.1.23:8765/").unwrap();
        let lines: Vec<&str> = qr.lines().collect();
        assert!(lines.len() > 10);
        let w = lines[0].chars().count();
        assert!(lines.iter().all(|l| l.chars().count() == w));
        assert!(qr.contains('█') || qr.contains('▀') || qr.contains('▄'));
    }

    #[test]
    fn data_contains_animation_tracks() {
        let m = crate::compile("model x\nbone b\ncube c size 1 1 1 at 0 0 0\nanim walk length 1 loop\nswing b rot x 20").unwrap();
        let d = data_json(&m, &[], None);
        assert_eq!(d["animations"][0]["loop"], json!("loop"));
        assert_eq!(d["animations"][0]["tracks"][0]["keys"].as_array().unwrap().len(), 9);
    }
}
