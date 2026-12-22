//! Procedural materials (the dragon's `textur_hd.py` painters, generalised): paint faces by rule
//! (`selector=preset[:#color]`) without random noise, in high resolution. Patterns run in cube
//! coordinates, so they continue across neighbouring cubes with the same orientation.
//!
//! Presets: scales, plates, horn, membrane, eye, glow, claw, fur, stone, wood, metal, cloth,
//! leather, flat. Every preset has a 5-tone ramp (index 2 = base colour); `:#rrggbb` derives a
//! new ramp from that base colour.

use crate::geom::{self, Quad};
use crate::model::{Face, Model, Rgb};
use crate::render::Pose;
use crate::texture::{self, Texture};

pub const PRESETS: [(&str, &str); 14] = [
    ("scales", "ruhige Schuppen-Felder (je Feld einer von 3 Tönen, weiche Fase), Licht von oben"),
    ("plates", "Panzerketten-Platten: helle Oberkante, Schattenfuge, mittige Lasche"),
    ("horn", "Verlauf dunkler Ansatz -> helle Spitze, Längsrille, Segmentringe"),
    ("membrane", "Flughaut: dunkel am Knochen, Flammenzungen zur Hinterkante, dunkler Saum"),
    ("eye", "glühendes Auge mit schwarzer Schlitzpupille und orangem Rand (leuchtet)"),
    ("glow", "heller Glutkern mit Verlauf nach aussen (leuchtet)"),
    ("claw", "Kralle/Zahn: Ansatz beige -> Spitze weiss"),
    ("fur", "Fell-Strähnen von oben nach unten"),
    ("stone", "Stein: unregelmässige Felder mit Fugen"),
    ("wood", "Holz: Maserung längs, Jahresringe auf den Stirnseiten"),
    ("metal", "Metall: gebürstet, helle Kante oben, dunkle unten"),
    ("cloth", "Stoff: feines Gewebe-Muster"),
    ("leather", "Leder: weiche Flecken und Nahtkante"),
    ("flat", "eine Farbe mit weicher Kante, nur Licht von oben"),
];

fn hexs(h: [&str; 5]) -> [[f64; 3]; 5] {
    h.map(|s| {
        let p = |i: usize| u8::from_str_radix(&s[i..i + 2], 16).unwrap() as f64;
        [p(1), p(3), p(5)]
    })
}

/// Default ramps (dragon colours measured from the reference picture, others neutral).
pub fn default_ramp(preset: &str) -> [[f64; 3]; 5] {
    match preset {
        "scales" => hexs(["#03282b", "#05474d", "#046e77", "#0a8d95", "#2fb3b6"]),
        "plates" => hexs(["#8c765a", "#c2a984", "#ead8b8", "#f8ecd6", "#fffaf0"]),
        "horn" => hexs(["#4e1904", "#8e340a", "#d65a0f", "#f58a1c", "#ffcb5c"]),
        "membrane" => hexs(["#7a2604", "#c24606", "#f56f08", "#fc9a10", "#ffc63c"]),
        "claw" => hexs(["#7d6a4e", "#b49e7a", "#e4d6bb", "#f4ecdc", "#ffffff"]),
        "glow" | "eye" => hexs(["#8c1200", "#ff6a00", "#ffa514", "#ffd94a", "#fff6c0"]),
        "fur" => hexs(["#3b2412", "#5e3a1e", "#8a5a2b", "#a8743e", "#c8975e"]),
        "stone" => hexs(["#3c3c40", "#59595e", "#7a7a80", "#94949a", "#b4b4ba"]),
        "wood" => hexs(["#3b2510", "#5a3a1a", "#7d5428", "#9a6c36", "#b88a4c"]),
        "metal" => hexs(["#3a3d44", "#5d626c", "#8a909c", "#b4bac6", "#e6ecf4"]),
        "cloth" => hexs(["#2a2f5a", "#3c4380", "#5560a8", "#717cc2", "#98a2dc"]),
        "leather" => hexs(["#2e1a0e", "#4a2c18", "#6b4226", "#875634", "#a8714a"]),
        _ => hexs(["#404040", "#606060", "#808080", "#a0a0a0", "#c0c0c0"]),
    }
}

/// A ramp around `base`: two darker and two lighter tones, slightly hue-shifted like pixel artists do
/// (shadows cooler, lights warmer).
pub fn ramp_from(base: Rgb) -> [[f64; 3]; 5] {
    let b = [base[0] as f64, base[1] as f64, base[2] as f64];
    let k = [0.42, 0.68, 1.0, 1.22, 1.45];
    let shift = [[-6.0, 0.0, 10.0], [-3.0, 0.0, 5.0], [0.0, 0.0, 0.0], [6.0, 3.0, -4.0], [14.0, 8.0, -6.0]];
    let mut out = [[0.0; 3]; 5];
    for i in 0..5 {
        for c in 0..3 {
            let v = if k[i] <= 1.0 { b[c] * k[i] } else { b[c] + (255.0 - b[c]) * (k[i] - 1.0) * 0.9 };
            out[i][c] = (v + shift[i][c]).clamp(0.0, 255.0);
        }
    }
    out
}

fn ramp_at(r: &[[f64; 3]; 5], level: f64) -> [u8; 4] {
    let t = (level + 2.0).clamp(0.0, 4.0);
    let i = (t.floor() as usize).min(3);
    let f = t - i as f64;
    let mut c = [0u8; 4];
    for k in 0..3 {
        c[k] = (r[i][k] * (1.0 - f) + r[i + 1][k] * f).round().clamp(0.0, 255.0) as u8;
    }
    c[3] = 255;
    c
}

fn hash(a: i64, b: i64, salt: u64) -> f64 {
    let mut h = (a as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (b as u64).wrapping_mul(0xC2B2_AE3D_27D4_EB4F) ^ salt;
    h ^= h >> 31;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^= h >> 29;
    (h % 10_000) as f64 / 10_000.0
}

/// Which faces a rule touches.
#[derive(Clone, Debug, PartialEq)]
pub enum FaceSel {
    All,
    Sides,
    One(Face),
}

#[derive(Clone, Debug)]
pub struct Rule {
    pub bone: String,
    pub cube: Option<String>,
    pub faces: FaceSel,
    pub preset: String,
    pub ramp: [[f64; 3]; 5],
    /// pattern cell size in model pixels (scales, stone, plates)
    pub cell: f64,
    /// only cubes whose centre (rest pose, world) lies in this box: x0,y0,z0,x1,y1,z1
    pub region: Option<[f64; 6]>,
}

/// Wildcard match: `*` stands for any text (any number of `*`).
pub fn glob(pat: &str, s: &str) -> bool {
    let parts: Vec<&str> = pat.split('*').collect();
    if parts.len() == 1 {
        return pat == s;
    }
    let (first, last) = (parts[0], parts[parts.len() - 1]);
    if !s.starts_with(first) || s.len() < first.len() + last.len() || !s.ends_with(last) {
        return false;
    }
    let mut rest = &s[first.len()..s.len() - last.len()];
    for mid in &parts[1..parts.len() - 1] {
        match rest.find(mid) {
            Some(i) => rest = &rest[i + mid.len()..],
            None => return false,
        }
    }
    true
}

/// `bone[.cube][@face][x0,y0,z0,x1,y1,z1]=preset[:#rrggbb][:cell]`; `*` works as wildcard
/// (`fluegel_*`, `*_horn`). The box in brackets limits the rule to cubes whose centre lies inside
/// (useful for `.geo.json`, where cubes have no names, only `cube1`, `cube2` …).
pub fn parse_rule(s: &str) -> Result<Rule, String> {
    let (sel, rhs) = s.split_once('=').ok_or(format!("Regel «{s}»: erwartet auswahl=material, z. B. body=scales"))?;
    let (sel, region) = match sel.split_once('[') {
        None => (sel, None),
        Some((a, b)) => {
            let inner = b.trim_end_matches(']');
            let v: Vec<f64> = inner.split(',').map(|x| x.trim().parse::<f64>()).collect::<Result<_, _>>().map_err(|_| format!("Bereich «[{inner}]»: Zahlen erwartet"))?;
            if v.len() != 6 {
                return Err(format!("Bereich «[{inner}]»: sechs Zahlen x0,y0,z0,x1,y1,z1"));
            }
            (a, Some([v[0], v[1], v[2], v[3], v[4], v[5]]))
        }
    };
    let sel = if sel.is_empty() { "*" } else { sel };
    let (sel, faces) = match sel.split_once('@') {
        None => (sel, FaceSel::All),
        Some((a, f)) => (
            a,
            match f {
                "sides" => FaceSel::Sides,
                "all" => FaceSel::All,
                "north" | "front" => FaceSel::One(Face::NegZ),
                "south" | "back" => FaceSel::One(Face::PosZ),
                "east" | "+x" => FaceSel::One(Face::PosX),
                "west" | "-x" => FaceSel::One(Face::NegX),
                "up" | "top" => FaceSel::One(Face::PosY),
                "down" | "bottom" => FaceSel::One(Face::NegY),
                o => return Err(format!("Seite «{o}» unbekannt (front back +x -x top bottom sides all)")),
            },
        ),
    };
    let (bone, cube) = match sel.split_once('.') {
        Some((b, c)) => (b.to_string(), Some(c.to_string())),
        None => (sel.to_string(), None),
    };
    let mut parts = rhs.split(':');
    let preset = parts.next().unwrap_or("").to_string();
    if !PRESETS.iter().any(|p| p.0 == preset) {
        return Err(format!("Material «{preset}» unbekannt. Erlaubt: {}", PRESETS.map(|p| p.0).join(", ")));
    }
    let mut ramp = default_ramp(&preset);
    let mut cell = match preset.as_str() {
        "scales" => 1.0,
        "stone" => 3.0,
        "plates" => 2.0,
        _ => 1.0,
    };
    for p in parts {
        if p.starts_with('#') {
            let c = crate::parse::parse_color(p, 0).map_err(|e| e.msg)?;
            ramp = ramp_from(c);
        } else if let Ok(v) = p.parse::<f64>() {
            cell = v.max(0.1);
        } else {
            return Err(format!("«{p}» in Regel «{s}»: erwartet #rrggbb oder eine Zellgrösse"));
        }
    }
    Ok(Rule { bone, cube, faces, preset, ramp, cell, region })
}

fn rule_for<'a>(rules: &'a [Rule], m: &Model, q: &Quad, centre: [f64; 3]) -> Option<&'a Rule> {
    let b = &m.bones[q.bone];
    let c = &b.cubes[q.cube];
    // the last matching rule wins, so general rules first and exceptions after
    rules.iter().rev().find(|r| {
        glob(&r.bone, &b.name)
            && r.cube.as_ref().is_none_or(|p| glob(p, &c.name))
            && r.region.is_none_or(|x| (0..3).all(|a| centre[a] >= x[a].min(x[a + 3]) && centre[a] <= x[a].max(x[a + 3])))
            && match &r.faces {
                FaceSel::All => true,
                FaceSel::Sides => !matches!(q.face, Face::PosY | Face::NegY),
                FaceSel::One(f) => *f == q.face,
            }
    })
}

/// Paints every face matched by a rule. Returns the number of faces painted.
pub fn paint(m: &Model, tex: &mut Texture, rules: &[Rule]) -> usize {
    let pose = Pose::new();
    let quads = geom::quads(m, &pose);
    let (sx, sy) = (tex.w as f64 / m.tex_w.max(1) as f64, tex.h as f64 / m.tex_h.max(1) as f64);
    let mut painted = 0;
    let mut centres = std::collections::HashMap::new();
    for q in &quads {
        let e = centres.entry((q.bone, q.cube)).or_insert(([0.0f64; 3], 0.0f64));
        for p in q.p {
            for a in 0..3 {
                e.0[a] += p[a];
            }
            e.1 += 1.0;
        }
    }
    for q in &quads {
        let (sum, n) = centres[&(q.bone, q.cube)];
        let centre = [sum[0] / n, sum[1] / n, sum[2] / n];
        let Some(r) = rule_for(rules, m, q, centre) else { continue };
        let c = &m.bones[q.bone].cubes[q.cube];
        let ((ua, _), (va, _)) = texture::axes(q.face);
        let (lu, lv) = (c.size[ua].abs().max(1e-6), c.size[va].abs().max(1e-6));
        // longest cube axis = "length" for horn/claw gradients; its direction decides base vs tip
        let long = (0..3).max_by(|a, b| c.size[*a].abs().total_cmp(&c.size[*b].abs())).unwrap();
        let world_up = q.n[1];
        let salt = (q.bone as u64) << 20 ^ (q.cube as u64) << 4;
        let mut touched = false;
        // a wildcard rule (e.g. "*=scales") paints around glowing texels (eyes, embers) instead of
        // over them; a rule that names the bone or cube, or glows itself, replaces them
        let general = r.bone.contains('*') && r.cube.as_ref().is_none_or(|p| p.contains('*'));
        let keep_glow = general && !matches!(r.preset.as_str(), "eye" | "glow");
        // a face that is fully transparent is blank (new model), not a cut-out: paint all of it
        let mut any_opaque = false;
        geom::each_texel(q, sx, sy, |tx, ty, _, _, _| {
            if tx >= 0 && ty >= 0 && tx < tex.w as i64 && ty < tex.h as i64 && tex.rgba[((ty as u32 * tex.w + tx as u32) as usize) * 4 + 3] > 0 {
                any_opaque = true;
            }
        });
        geom::each_texel(q, sx, sy, |tx, ty, _, s, t| {
            let i = (ty.max(0) as u32 * tex.w + tx.max(0) as u32) as usize;
            if tx < 0 || ty < 0 || tx >= tex.w as i64 || ty >= tex.h as i64 {
                return;
            }
            let old_a = tex.rgba[i * 4 + 3];
            if old_a == 0 && any_opaque {
                return; // keep cut-outs (jagged membrane edges etc.)
            }
            if keep_glow && tex.emit.get(i).is_some_and(|e| *e != 0) {
                return;
            }
            // cube-space point on the face
            let lp = [0, 1, 2].map(|k| q.local[0][k] + s * (q.local[1][k] - q.local[0][k]) + t * (q.local[3][k] - q.local[0][k]));
            let (a, b) = (lp[ua], lp[va]); // face plane coordinates (model px)
            // position along the long axis 0..1 (0 = from-side)
            let along = ((lp[long] - c.from[long]) / c.size[long].abs().max(1e-6)).clamp(0.0, 1.0);
            // vertical position on side faces 0 (bottom) .. 1 (top)
            let vert = if q.face == Face::PosY || q.face == Face::NegY { 0.5 } else { ((lp[1] - c.from[1]) / c.size[1].abs().max(1e-6)).clamp(0.0, 1.0) };
            let edge_d = [s * lu, (1.0 - s) * lu, t * lv, (1.0 - t) * lv].into_iter().fold(f64::MAX, f64::min);
            let mut glow = false;
            let level: f64 = match r.preset.as_str() {
                "scales" => {
                    let cs = r.cell;
                    let (ci, cj) = ((a / cs).floor() as i64, (b / cs).floor() as i64);
                    let tone = [-0.3, 0.0, 0.25][(hash(ci, cj, salt ^ 7) * 3.0) as usize % 3];
                    let (fa, fb) = ((a / cs).rem_euclid(1.0), (b / cs).rem_euclid(1.0));
                    let bevel = if fa < 0.15 || fb < 0.15 { 0.18 } else if fa > 0.85 || fb > 0.85 { -0.22 } else { 0.0 };
                    tone + bevel + 0.5 * world_up + 0.4 * (vert - 0.5)
                }
                "plates" => {
                    let ph = r.cell;
                    let fb = (lp[1] / ph).rem_euclid(1.0);
                    let mid = (s - 0.5).abs();
                    let mut l = 0.2 + 0.4 * world_up;
                    if fb > 0.82 {
                        l += 0.8; // bright upper edge
                    } else if fb < 0.16 {
                        l -= 1.1; // shadow seam
                    }
                    if mid < 0.14 && fb > 0.16 && fb < 0.42 {
                        l += 0.45; // central tab
                    }
                    l
                }
                "horn" | "claw" => {
                    let g = along * 3.2 - 1.6;
                    let ring = if (along * 6.0).fract() < 0.08 { -0.5 } else { 0.0 };
                    let groove = if r.preset == "horn" && (s - 0.5).abs() < 0.06 { -0.4 } else { 0.0 };
                    g + ring + groove + 0.3 * world_up
                }
                "membrane" => {
                    let near_bone = 1.0 - t; // v runs from the bone downwards
                    let tongue = ((s * 9.0).sin() * 0.5 + 0.5) * 0.9;
                    let mut l = -1.2 * near_bone.powf(3.0) + if t > 0.55 { tongue * (t - 0.55) * 4.0 } else { 0.0 };
                    if edge_d < 0.15 {
                        l -= 0.9;
                    }
                    l
                }
                "eye" => {
                    glow = true;
                    let (dx, dy) = ((s - 0.5) * lu, (t - 0.5) * lv);
                    let r2 = ((s - 0.5) * 2.0).powi(2) + ((t - 0.5) * 2.0).powi(2);
                    if dx.abs() < (lu * 0.12).max(0.15) && dy.abs() < lv * 0.42 {
                        -9.0 // pupil, painted black below
                    } else if r2 > 0.75 {
                        -0.6
                    } else {
                        1.6 - r2 * 1.2
                    }
                }
                "glow" => {
                    glow = true;
                    let r2 = ((s - 0.5) * 2.0).powi(2) + ((t - 0.5) * 2.0).powi(2);
                    2.0 - r2 * 2.2
                }
                "fur" => {
                    let strand = hash((a * 2.0).floor() as i64, 0, salt) - 0.5;
                    let len = (b * 2.0 + hash((a * 2.0).floor() as i64, 1, salt) * 3.0).rem_euclid(3.0) / 3.0;
                    strand * 0.9 + (len - 0.5) * 0.6 + 0.5 * world_up + 0.6 * (vert - 0.5)
                }
                "stone" => {
                    let cs = r.cell;
                    let off = if ((b / cs).floor() as i64) % 2 == 0 { 0.0 } else { cs * 0.5 };
                    let (ci, cj) = (((a + off) / cs).floor() as i64, (b / cs).floor() as i64);
                    let (fa, fb) = (((a + off) / cs).rem_euclid(1.0), (b / cs).rem_euclid(1.0));
                    let seam = fa < 0.1 || fb < 0.12;
                    let tone = hash(ci, cj, salt ^ 3) * 0.9 - 0.45;
                    if seam { -1.3 } else { tone + 0.4 * world_up }
                }
                "wood" => {
                    if q.face == match long { 0 => Face::PosX, 1 => Face::PosY, _ => Face::PosZ }
                        || q.face == match long { 0 => Face::NegX, 1 => Face::NegY, _ => Face::NegZ }
                    {
                        let r = (((s - 0.5) * lu).powi(2) + ((t - 0.5) * lv).powi(2)).sqrt();
                        if (r * 2.0).fract() < 0.25 { -0.7 } else { 0.3 }
                    } else {
                        let across = if long == ua { b } else { a };
                        let grain = ((across * 3.0) + (if long == ua { a } else { b } * 0.4).sin()).sin();
                        grain * 0.5 + 0.2 * world_up
                    }
                }
                "metal" => {
                    let brush = hash((b * 4.0).floor() as i64, 0, salt) * 0.4 - 0.2;
                    let mut l = 0.3 * world_up + brush + (vert - 0.5) * 1.2;
                    if edge_d < 0.2 {
                        l += if vert > 0.5 || world_up > 0.5 { 0.9 } else { -0.8 };
                    }
                    l
                }
                "cloth" => {
                    let wv = (((a * 4.0).floor() as i64 + (b * 4.0).floor() as i64) % 2) as f64;
                    wv * 0.25 - 0.1 + 0.4 * world_up + 0.3 * (vert - 0.5)
                }
                "leather" => {
                    let blot = hash((a * 0.8).floor() as i64, (b * 0.8).floor() as i64, salt) * 0.5 - 0.25;
                    let stitch = edge_d > 0.3 && edge_d < 0.45 && ((a + b) * 3.0).fract() < 0.5;
                    blot + 0.4 * world_up + if stitch { 0.9 } else { 0.0 } + if edge_d < 0.2 { -0.6 } else { 0.0 }
                }
                _ => {
                    let mut l = 0.45 * world_up + 0.3 * (vert - 0.5);
                    if edge_d < 0.12 {
                        l -= 0.35;
                    }
                    l
                }
            };
            let mut px = if level < -8.0 { [8, 6, 6, 255] } else { ramp_at(&r.ramp, level) };
            px[3] = if any_opaque { old_a } else { 255 };
            tex.set(tx, ty, px);
            if glow {
                tex.set_emit(tx, ty);
            } else if !tex.emit.is_empty() {
                tex.emit[i] = 0;
            }
            touched = true;
        });
        if touched {
            painted += 1;
        }
    }
    painted
}
