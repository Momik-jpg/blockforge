//! Parser for the `.bf` description language. Line based; `#` starts a comment.
//! Indentation is only for readability: a `cube` belongs to the last `bone` above it.

use std::fmt;

use crate::model::{Channel, Face, FaceUv, LoopMode, Rgb, Vec3};

/// `#rrggbb` (the `#` is optional).
pub fn parse_color(s: &str, line: usize) -> Result<Rgb, BfError> {
    let h = s.trim_start_matches('#');
    let ok = h.len() == 6 && h.chars().all(|c| c.is_ascii_hexdigit());
    if !ok {
        return err(line, format!("Farbe «{s}» ungültig, erwartet z. B. #8a5a2b"));
    }
    let p = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).unwrap();
    Ok([p(0), p(2), p(4)])
}

#[derive(Clone, Debug, PartialEq)]
pub struct BfError {
    pub line: usize,
    pub msg: String,
}

impl fmt::Display for BfError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Zeile {}: {}", self.line, self.msg)
    }
}

impl std::error::Error for BfError {}

/// Top-level `.bf` commands, for "did you mean" hints.
const COMMANDS: &[&str] = &["model", "texture", "style", "bone", "cube", "mirror", "uv", "locator", "mark", "paint", "anim", "key", "swing", "sound", "event"];
/// Cube options, for "did you mean" hints.
const CUBE_OPTIONS: &[&str] = &["size", "at", "from", "on", "above", "below", "align", "gap", "inflate", "rotate", "pivot", "uv", "mirror", "color", "face"];

pub fn err<T>(line: usize, msg: impl Into<String>) -> Result<T, BfError> {
    Err(BfError { line, msg: msg.into() })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    PosX,
    NegX,
    PosY,
    NegY,
    PosZ,
    NegZ,
}

impl Side {
    pub fn axis(self) -> usize {
        match self {
            Side::PosX | Side::NegX => 0,
            Side::PosY | Side::NegY => 1,
            Side::PosZ | Side::NegZ => 2,
        }
    }

    pub fn face(self) -> Face {
        match self {
            Side::PosX => Face::PosX,
            Side::NegX => Face::NegX,
            Side::PosY => Face::PosY,
            Side::NegY => Face::NegY,
            Side::PosZ => Face::PosZ,
            Side::NegZ => Face::NegZ,
        }
    }

    pub fn positive(self) -> bool {
        matches!(self, Side::PosX | Side::PosY | Side::PosZ)
    }

    /// `top`/`bottom`, `front` (= -z, the side Blockbench shows as the front of an entity)/`back`,
    /// and explicit axes `+x -x +y -y +z -z`.
    pub fn parse(tok: &str) -> Option<Side> {
        Some(match tok {
            "top" | "+y" => Side::PosY,
            "bottom" | "-y" => Side::NegY,
            "front" | "-z" => Side::NegZ,
            "back" | "+z" => Side::PosZ,
            "+x" => Side::PosX,
            "-x" => Side::NegX,
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct CubeRef {
    /// `None` when only the cube name was given; resolved by searching all bones.
    pub bone: Option<String>,
    pub cube: String,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    /// Bottom-center point: x/z centered, y = underside.
    At(Vec3),
    /// Minimum corner.
    From(Vec3),
    /// Next to another cube, centered on the other axes unless aligned.
    Rel {
        target: CubeRef,
        side: Side,
        align: Vec<Side>,
        gap: f64,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct CubeStmt {
    pub name: String,
    pub size: Vec3,
    pub place: Place,
    pub inflate: f64,
    pub rotation: Vec3,
    pub pivot: Option<Vec3>,
    pub uv: Option<[f64; 2]>,
    pub mirror: bool,
    pub color: Option<Rgb>,
    /// per-face UV (Bedrock face names); empty = box UV
    pub faces: Vec<FaceUv>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    Model(String),
    /// width, height, optional existing PNG
    Texture(u32, u32, Option<String>),
    Bone {
        name: String,
        parent: Option<String>,
        pivot: Vec3,
        rotation: Vec3,
        color: Option<Rgb>,
    },
    /// Colour faces of one cube (`cube: Some`) or of every cube in a bone.
    Paint {
        bone: String,
        cube: Option<String>,
        faces: Vec<Face>,
        color: Rgb,
        /// also emissive (glowmask)
        glow: bool,
    },
    Style { noise: Option<f64>, edge: Option<f64>, shade: Option<f64>, density: Option<u32>, fur: Option<f64>, hue: Option<f64> },
    /// `mark bone.cube side u v w h #rrggbb [glow]`
    Mark { bone: String, cube: String, face: Face, rect: [f64; 4], color: Rgb, glow: bool },
    Cube(CubeStmt),
    Mirror { src: String, dst: String },
    UvAuto,
    /// Named point in the last bone (editor space)
    Locator { name: String, offset: Vec3, rotation: Option<Vec3> },
    Anim {
        name: String,
        length: f64,
        loop_mode: LoopMode,
        /// full JSON key, if not animation.<model>.<name>
        key: Option<String>,
    },
    Key {
        bone: String,
        channel: Channel,
        time: f64,
        value: Vec3,
        ease: String,
    },
    /// Sine swing over the whole animation, e.g. arms in a walk cycle.
    Swing {
        bone: String,
        channel: Channel,
        axis: usize,
        amp: f64,
        phase: f64,
        offset: f64,
    },
    Sound { time: f64, id: String },
    Event { time: f64, text: String },
}

/// Easing names GeckoLib 4 and 5 know (formats.md §3.2), plus `step` handled by blockforge.
pub const EASINGS: &[&str] = &[
    "linear", "step", "catmullrom",
    "easeInSine", "easeOutSine", "easeInOutSine",
    "easeInQuad", "easeOutQuad", "easeInOutQuad",
    "easeInCubic", "easeOutCubic", "easeInOutCubic",
    "easeInQuart", "easeOutQuart", "easeInOutQuart",
    "easeInQuint", "easeOutQuint", "easeInOutQuint",
    "easeInExpo", "easeOutExpo", "easeInOutExpo",
    "easeInCirc", "easeOutCirc", "easeInOutCirc",
    "easeInBack", "easeOutBack", "easeInOutBack",
    "easeInElastic", "easeOutElastic", "easeInOutElastic",
    "easeInBounce", "easeOutBounce", "easeInOutBounce",
];

fn channel(t: &mut Toks) -> Result<Channel, BfError> {
    match t.word("Kanal (rot, pos oder scale)")? {
        "rot" | "rotation" => Ok(Channel::Rotation),
        "pos" | "position" => Ok(Channel::Position),
        "scale" => Ok(Channel::Scale),
        o => err(t.line, format!("Kanal «{o}» unbekannt (rot, pos oder scale)")),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub no: usize,
    pub stmt: Stmt,
}

struct Toks<'a> {
    toks: Vec<&'a str>,
    pos: usize,
    line: usize,
}

impl<'a> Toks<'a> {
    fn next(&mut self) -> Option<&'a str> {
        let t = self.toks.get(self.pos).copied();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn peek(&self) -> Option<&'a str> {
        self.toks.get(self.pos).copied()
    }

    fn word(&mut self, what: &str) -> Result<&'a str, BfError> {
        match self.next() {
            Some(t) => Ok(t),
            None => err(self.line, format!("{what} fehlt")),
        }
    }

    fn num(&mut self, what: &str) -> Result<f64, BfError> {
        let t = self.word(what)?;
        match t.parse::<f64>() {
            Ok(v) if v.is_finite() => Ok(v),
            _ => err(self.line, format!("{what}: «{t}» ist keine Zahl")),
        }
    }

    fn vec3(&mut self, what: &str) -> Result<Vec3, BfError> {
        Ok([self.num(what)?, self.num(what)?, self.num(what)?])
    }

    fn side(&mut self, what: &str) -> Result<Side, BfError> {
        let t = self.word(what)?;
        Side::parse(t).ok_or_else(|| BfError {
            line: self.line,
            msg: format!(
                "{what}: «{t}» ist keine Seite (erlaubt: top bottom front back +x -x +y -y +z -z)"
            ),
        })
    }

    fn cube_ref(&mut self) -> Result<CubeRef, BfError> {
        let t = self.word("Bezug (bone.cube)")?;
        Ok(match t.split_once('.') {
            Some((b, c)) if !b.is_empty() && !c.is_empty() => CubeRef {
                bone: Some(b.to_string()),
                cube: c.to_string(),
            },
            Some(_) => return err(self.line, format!("Bezug «{t}» ist unvollständig")),
            None => CubeRef { bone: None, cube: t.to_string() },
        })
    }

    fn done(&self) -> Result<(), BfError> {
        match self.peek() {
            None => Ok(()),
            Some(t) => err(self.line, format!("unerwartetes Wort «{t}»")),
        }
    }
}

fn valid_name(s: &str) -> bool {
    !s.is_empty()
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && s.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
}

fn name(t: &mut Toks, what: &str) -> Result<String, BfError> {
    let n = t.word(what)?;
    if !valid_name(n) {
        return err(
            t.line,
            format!("{what} «{n}» ist ungültig (nur Buchstaben, Ziffern, _ und -; mit Buchstabe oder _ beginnen)"),
        );
    }
    Ok(n.to_string())
}

/// A comment is a `#` at the start of a word that is followed by a space, another `#`, `-`
/// or the end of the line. `#8a5a2b` stays, because it is a colour.
fn strip_comment(line: &str) -> &str {
    let b = line.as_bytes();
    for (i, &c) in b.iter().enumerate() {
        if c != b'#' {
            continue;
        }
        let word_start = i == 0 || b[i - 1].is_ascii_whitespace();
        let next = b.get(i + 1).copied();
        let comment_like = matches!(next, None | Some(b' ' | b'\t' | b'#' | b'-' | b'\r'));
        if word_start && comment_like {
            return &line[..i];
        }
    }
    line
}

pub fn parse(src: &str) -> Result<Vec<Line>, BfError> {
    let mut out = Vec::new();
    for (i, raw) in src.lines().enumerate() {
        let no = i + 1;
        let text = strip_comment(raw);
        let toks: Vec<&str> = text.split_whitespace().collect();
        if toks.is_empty() {
            continue;
        }
        let mut t = Toks { toks, pos: 0, line: no };
        let kw = t.next().unwrap();
        let stmt = match kw {
            "model" => {
                let n = name(&mut t, "Modellname")?;
                Stmt::Model(n)
            }
            "texture" => {
                let s = t.word("Texturgrösse (z. B. 64x64)")?;
                let parsed = s
                    .split_once('x')
                    .and_then(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)));
                let (w, h) = match parsed {
                    Some((w, h)) if w > 0 && h > 0 => (w, h),
                    _ => return err(no, format!("Texturgrösse «{s}» ungültig, erwartet z. B. 64x64")),
                };
                let file = match t.next() {
                    None => None,
                    Some("file") => Some(t.word("Dateiname nach file")?.to_string()),
                    Some(o) => return err(no, format!("unerwartetes Wort «{o}» (meintest du file?)")),
                };
                t.done()?;
                Stmt::Texture(w, h, file)
            }
            "locator" => {
                let n = t.word("Locator-Name")?.to_string();
                let offset = t.vec3("Position")?;
                let rotation = match t.next() {
                    None => None,
                    Some("rot") => Some(t.vec3("rot")?),
                    Some(o) => return err(no, format!("unerwartetes Wort «{o}» (rot x y z?)")),
                };
                t.done()?;
                Stmt::Locator { name: n, offset, rotation }
            }
            "mark" => {
                let r = t.word("Ziel bone.cube")?;
                let Some((bone, cube)) = r.split_once('.') else {
                    return err(no, "mark braucht bone.cube, z. B. mark head.skull front 1 1 1 1 #00ff00");
                };
                let side = t.side("Seite")?;
                let rect = [t.num("u")?, t.num("v")?, t.num("Breite")?, t.num("Höhe")?];
                if rect[2] <= 0.0 || rect[3] <= 0.0 {
                    return err(no, "Breite und Höhe müssen grösser als 0 sein");
                }
                let color = parse_color(t.word("Farbe")?, no)?;
                let glow = match t.next() {
                    None => false,
                    Some("glow") => true,
                    Some(o) => return err(no, format!("unerwartetes Wort «{o}» (glow?)")),
                };
                Stmt::Mark { bone: bone.into(), cube: cube.into(), face: side.face(), rect, color, glow }
            }
            "paint" => {
                let r = t.word("Ziel (bone oder bone.cube)")?;
                let (bone, cube) = match r.split_once('.') {
                    Some((b, c)) => (b.to_string(), Some(c.to_string())),
                    None => (r.to_string(), None),
                };
                let mut faces = Vec::new();
                let mut color = None;
                let mut glow = false;
                while let Some(k) = t.next() {
                    if k == "glow" {
                        glow = true;
                        continue;
                    }
                    if k.starts_with('#') {
                        color = Some(parse_color(k, no)?);
                        continue;
                    }
                    match k {
                        "all" => faces.extend(Face::ALL),
                        "sides" => faces.extend([Face::PosX, Face::NegX, Face::PosZ, Face::NegZ]),
                        other => match Side::parse(other) {
                            Some(s) => faces.push(s.face()),
                            None => return err(no, format!("«{other}» ist keine Seite (top bottom front back +x -x +z -z sides all)")),
                        },
                    }
                }
                let Some(color) = color else { return err(no, "Farbe fehlt, z. B. #8a5a2b") };
                if faces.is_empty() {
                    faces.extend(Face::ALL);
                }
                Stmt::Paint { bone, cube, faces, color, glow }
            }
            "style" => {
                let (mut noise, mut edge, mut shade, mut density, mut fur, mut hue) = (None, None, None, None, None, None);
                while let Some(k) = t.next() {
                    match k {
                        "noise" => noise = Some(t.num("noise")?.clamp(0.0, 1.0)),
                        "edge" => edge = Some(t.num("edge")?.clamp(0.0, 1.0)),
                        "shade" => shade = Some(t.num("shade")?.clamp(0.0, 1.0)),
                        "fur" => fur = Some(t.num("fur")?.clamp(0.0, 1.0)),
                        "hue" => hue = Some(t.num("hue")?.clamp(0.0, 45.0)),
                        "density" => {
                            let d = t.num("density")?;
                            if !(1.0..=8.0).contains(&d) || d.fract() != 0.0 {
                                return err(no, "density muss 1 bis 8 sein (ganze Zahl)");
                            }
                            density = Some(d as u32);
                        }
                        o => return err(no, format!("unbekannte style-Option «{o}» (noise, edge, shade, density, fur, hue).{}", crate::did_you_mean(o, ["noise", "edge", "shade", "density", "fur", "hue"]))),
                    }
                }
                Stmt::Style { noise, edge, shade, density, fur, hue }
            }
            "bone" => {
                let n = name(&mut t, "Bone-Name")?;
                let mut parent = None;
                let mut pivot = [0.0; 3];
                let mut rotation = [0.0; 3];
                let mut color = None;
                while let Some(k) = t.next() {
                    match k {
                        "parent" => parent = Some(name(&mut t, "Parent")?),
                        "pivot" => pivot = t.vec3("pivot")?,
                        "rotate" => rotation = t.vec3("rotate")?,
                        "color" => color = Some(parse_color(t.word("Farbe")?, no)?),
                        other => return err(no, format!("unbekannte Bone-Option «{other}» (parent, pivot, rotate, color).{}", crate::did_you_mean(other, ["parent", "pivot", "rotate", "color"]))),
                    }
                }
                Stmt::Bone { name: n, parent, pivot, rotation, color }
            }
            "cube" => Stmt::Cube(parse_cube(&mut t)?),
            "rod" | "sphere" | "cylinder" => {
                for c in parse_shape(&mut t, kw)? {
                    out.push(Line { no, stmt: Stmt::Cube(c) });
                }
                continue;
            }
            "mirror" => {
                let src = name(&mut t, "Quell-Bone")?;
                match t.next() {
                    Some("->") => {}
                    _ => return err(no, "erwartet: mirror <quelle> -> <ziel>"),
                }
                let dst = name(&mut t, "Ziel-Bone")?;
                t.done()?;
                Stmt::Mirror { src, dst }
            }
            "uv" => {
                match t.next() {
                    Some("auto") => {}
                    _ => return err(no, "erwartet: uv auto"),
                }
                t.done()?;
                Stmt::UvAuto
            }
            "anim" => {
                let n = name(&mut t, "Animationsname")?;
                match t.next() {
                    Some("length") => {}
                    _ => return err(no, "erwartet: anim <name> length <sekunden> [loop|once|hold]"),
                }
                let length = t.num("length")?;
                if length <= 0.0 {
                    return err(no, "length muss grösser als 0 sein");
                }
                let mut loop_mode = LoopMode::Once;
                let mut key = None;
                while let Some(k) = t.next() {
                    match k {
                        "once" => loop_mode = LoopMode::Once,
                        "loop" => loop_mode = LoopMode::Loop,
                        "hold" => loop_mode = LoopMode::Hold,
                        "key" => key = Some(t.word("voller Animationsname nach key")?.to_string()),
                        o => return err(no, format!("«{o}»: erlaubt sind loop, once, hold, key <name>")),
                    }
                }
                Stmt::Anim { name: n, length, loop_mode, key }
            }
            "key" => {
                let bone = name(&mut t, "Bone")?;
                let channel = channel(&mut t)?;
                let time = t.num("Zeit")?;
                let first = t.num("Wert")?;
                // scale may be a single uniform number
                let value = match t.peek().map(|s| s.parse::<f64>()) {
                    Some(Ok(_)) => [first, t.num("Wert")?, t.num("Wert")?],
                    _ if channel == Channel::Scale => [first; 3],
                    _ => return err(no, "drei Werte x y z erwartet"),
                };
                let mut ease = "linear".to_string();
                if let Some(k) = t.next() {
                    if k != "ease" {
                        return err(no, format!("unerwartetes Wort «{k}» (meintest du ease?)"));
                    }
                    let e = t.word("Easing")?;
                    ease = EASINGS
                        .iter()
                        .find(|x| x.eq_ignore_ascii_case(e))
                        .map(|x| x.to_string())
                        .ok_or_else(|| BfError {
                            line: no,
                            msg: format!("Easing «{e}» unbekannt. Beispiele: linear, step, catmullrom, easeInOutSine"),
                        })?;
                }
                t.done()?;
                Stmt::Key { bone, channel, time, value, ease }
            }
            "swing" => {
                let bone = name(&mut t, "Bone")?;
                let channel = channel(&mut t)?;
                let axis = match t.word("Achse")? {
                    "x" => 0,
                    "y" => 1,
                    "z" => 2,
                    o => return err(no, format!("Achse «{o}»: x, y oder z")),
                };
                let amp = t.num("Ausschlag")?;
                let (mut phase, mut offset) = (0.0, 0.0);
                while let Some(k) = t.next() {
                    match k {
                        "phase" => phase = t.num("phase")?,
                        "offset" => offset = t.num("offset")?,
                        o => return err(no, format!("unbekannte swing-Option «{o}»")),
                    }
                }
                Stmt::Swing { bone, channel, axis, amp, phase, offset }
            }
            "sound" => {
                let time = t.num("Zeit")?;
                let id = t.word("Sound-ID (modid:name)")?.to_string();
                t.done()?;
                Stmt::Sound { time, id }
            }
            "event" => {
                let time = t.num("Zeit")?;
                let rest: Vec<&str> = t.toks[t.pos..].to_vec();
                if rest.is_empty() {
                    return err(no, "Text nach der Zeit fehlt");
                }
                Stmt::Event { time, text: rest.join(" ") }
            }
            other => return err(no, format!("unbekannter Befehl «{other}».{}", crate::did_you_mean(other, COMMANDS.iter().copied()))),
        };
        out.push(Line { no, stmt });
    }
    Ok(out)
}

fn parse_cube(t: &mut Toks) -> Result<CubeStmt, BfError> {
    let line = t.line;
    let n = name(t, "Würfelname")?;
    let mut size = None;
    let mut place: Option<Place> = None;
    let mut align = Vec::new();
    let mut gap = 0.0;
    let mut c = CubeStmt {
        name: n,
        size: [0.0; 3],
        place: Place::At([0.0; 3]),
        inflate: 0.0,
        rotation: [0.0; 3],
        pivot: None,
        uv: None,
        mirror: false,
        color: None,
        faces: Vec::new(),
    };
    let set_place =|p: Place, place: &mut Option<Place>| -> Result<(), BfError> {
        if place.is_some() {
            return err(line, "Position doppelt angegeben (nur eins von at/from/on/above/below)");
        }
        *place = Some(p);
        Ok(())
    };
    while let Some(k) = t.next() {
        match k {
            "size" => size = Some(t.vec3("size")?),
            "at" => set_place(Place::At(t.vec3("at")?), &mut place)?,
            "from" => set_place(Place::From(t.vec3("from")?), &mut place)?,
            "on" => {
                let target = t.cube_ref()?;
                let side = t.side("Seite nach «on»")?;
                set_place(Place::Rel { target, side, align: vec![], gap: 0.0 }, &mut place)?
            }
            "above" | "below" => {
                let target = t.cube_ref()?;
                let side = if k == "above" { Side::PosY } else { Side::NegY };
                set_place(Place::Rel { target, side, align: vec![], gap: 0.0 }, &mut place)?
            }
            "align" => {
                align.push(t.side("align")?);
                while let Some(s) = t.peek().and_then(Side::parse) {
                    t.next();
                    align.push(s);
                }
            }
            "gap" => gap = t.num("gap")?,
            "inflate" => c.inflate = t.num("inflate")?,
            "rotate" => c.rotation = t.vec3("rotate")?,
            "pivot" => c.pivot = Some(t.vec3("pivot")?),
            "uv" => c.uv = Some([t.num("uv")?, t.num("uv")?]),
            "mirror" => c.mirror = true,
            "color" => c.color = Some(parse_color(t.word("Farbe")?, line)?),
            "face" => {
                let n = t.word("Seite (north south east west up down)")?;
                if !crate::model::BEDROCK_FACES.contains(&n) {
                    return err(line, format!("face «{n}»: erlaubt sind north south east west up down"));
                }
                if c.faces.iter().any(|f| f.name == n) {
                    return err(line, format!("face {n} doppelt"));
                }
                let uv = [t.num("u")?, t.num("v")?];
                let size = [t.num("Breite")?, t.num("Höhe")?];
                let mut rotation = 0;
                if t.peek() == Some("rot") {
                    t.next();
                    let r = t.num("rot")?;
                    if r.rem_euclid(90.0) != 0.0 {
                        return err(line, "rot nur in 90°-Schritten");
                    }
                    rotation = r as i64;
                }
                c.faces.push(FaceUv { name: n.to_string(), uv, size, rotation });
            }
            other => return err(line, format!("unbekannte Würfel-Option «{other}».{}", crate::did_you_mean(other, CUBE_OPTIONS.iter().copied()))),
        }
    }
    c.size = size.ok_or_else(|| BfError { line, msg: "size fehlt".into() })?;
    let mut place = place.ok_or_else(|| BfError {
        line,
        msg: "Position fehlt (at, from, on, above oder below)".into(),
    })?;
    match &mut place {
        Place::Rel { align: a, gap: g, .. } => {
            *a = align;
            *g = gap;
        }
        _ if !align.is_empty() || gap != 0.0 => {
            return err(line, "align/gap gehen nur mit on, above oder below");
        }
        _ => {}
    }
    c.place = place;
    Ok(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_bone_and_cube() {
        let src = "model m\ntexture 64x32\nbone body pivot 0 12 0 # Rumpf\n  cube torso size 8 12 4 at 0 12 0\n";
        let l = parse(src).unwrap();
        assert_eq!(l.len(), 4);
        assert_eq!(l[1].stmt, Stmt::Texture(64, 32, None));
        match &l[3].stmt {
            Stmt::Cube(c) => {
                assert_eq!(c.size, [8.0, 12.0, 4.0]);
                assert_eq!(c.place, Place::At([0.0, 12.0, 0.0]));
            }
            s => panic!("{s:?}"),
        }
    }

    #[test]
    fn parses_relative_with_align() {
        let l = parse("cube arm size 4 12 4 on body.torso -x align top front gap 1").unwrap();
        match &l[0].stmt {
            Stmt::Cube(c) => assert_eq!(
                c.place,
                Place::Rel {
                    target: CubeRef { bone: Some("body".into()), cube: "torso".into() },
                    side: Side::NegX,
                    align: vec![Side::PosY, Side::NegZ],
                    gap: 1.0
                }
            ),
            s => panic!("{s:?}"),
        }
    }

    #[test]
    fn error_has_line_number() {
        let e = parse("model m\n\ncube x size 1 2 at 0 0 0").unwrap_err();
        assert_eq!(e.line, 3);
    }

    #[test]
    fn rejects_missing_position_and_bad_side() {
        assert!(parse("cube a size 1 1 1").unwrap_err().msg.contains("Position fehlt"));
        assert!(parse("cube a size 1 1 1 on b.c left").unwrap_err().msg.contains("keine Seite"));
        assert!(parse("cube a size 1 1 1 at 0 0 0 align top").is_err());
    }

    #[test]
    fn anim_statements() {
        let l = parse(
            "anim walk length 1 loop\nkey head rot 0.5 0 20 0 ease EASEINOUTSINE\nkey body scale 0 1.1\n\
             swing right_arm rot x 30 phase 0.5\nsound 0.5 mod:step\nevent 0.25 spawn smoke",
        )
        .unwrap();
        assert_eq!(l[0].stmt, Stmt::Anim { name: "walk".into(), length: 1.0, loop_mode: LoopMode::Loop, key: None });
        match &l[1].stmt {
            Stmt::Key { ease, value, .. } => {
                assert_eq!(ease, "easeInOutSine");
                assert_eq!(*value, [0.0, 20.0, 0.0]);
            }
            s => panic!("{s:?}"),
        }
        match &l[2].stmt {
            Stmt::Key { value, .. } => assert_eq!(*value, [1.1; 3]),
            s => panic!("{s:?}"),
        }
        assert!(matches!(l[3].stmt, Stmt::Swing { axis: 0, phase, .. } if phase == 0.5));
        assert_eq!(l[5].stmt, Stmt::Event { time: 0.25, text: "spawn smoke".into() });
        assert!(parse("key a rot 0 1 2").is_err());
        assert!(parse("key a rot 0 1 2 3 ease wobble").unwrap_err().msg.contains("unbekannt"));
        assert!(parse("anim a length 0").is_err());
    }

    #[test]
    fn comments_vs_colors() {
        assert_eq!(strip_comment("bone b # Rumpf"), "bone b ");
        assert_eq!(strip_comment("# ganze Zeile"), "");
        assert_eq!(strip_comment("#--- Abschnitt"), "");
        assert_eq!(strip_comment("paint b top #ff0000 # rot"), "paint b top #ff0000 ");
        assert_eq!(strip_comment("paint b top #ff0000"), "paint b top #ff0000");
    }

    #[test]
    fn colors_and_paint() {
        let l = parse(
            "texture 32x32 file skin.png\nbone b color #102030\ncube c size 1 1 1 at 0 0 0 color 8a5a2b\n\
             paint b.c top front #ffffff\npaint b #000000\nstyle noise 0.1 edge 2",
        )
        .unwrap();
        assert_eq!(l[0].stmt, Stmt::Texture(32, 32, Some("skin.png".into())));
        assert!(matches!(&l[1].stmt, Stmt::Bone { color: Some([16, 32, 48]), .. }));
        assert!(matches!(&l[2].stmt, Stmt::Cube(c) if c.color == Some([0x8a, 0x5a, 0x2b])));
        assert_eq!(
            l[3].stmt,
            Stmt::Paint { bone: "b".into(), cube: Some("c".into()), faces: vec![Face::PosY, Face::NegZ], color: [255; 3], glow: false }
        );
        assert!(matches!(&l[4].stmt, Stmt::Paint { cube: None, faces, .. } if faces.len() == 6));
        assert_eq!(l[5].stmt, Stmt::Style { noise: Some(0.1), edge: Some(1.0), shade: None, density: None, fur: None, hue: None });
        assert!(parse("paint b top").unwrap_err().msg.contains("Farbe fehlt"));
        assert!(parse("bone b color #12").is_err());
    }

    #[test]
    fn mirror_syntax() {
        let l = parse("mirror right_arm -> left_arm").unwrap();
        assert_eq!(l[0].stmt, Stmt::Mirror { src: "right_arm".into(), dst: "left_arm".into() });
        assert!(parse("mirror a b").is_err());
    }
}

fn shape_cube(name: String, from: Vec3, size: Vec3, color: Option<Rgb>, inflate: f64) -> CubeStmt {
    CubeStmt {
        name,
        size,
        place: Place::From(from),
        inflate,
        rotation: [0.0; 3],
        pivot: None,
        uv: None,
        mirror: false,
        color,
        faces: Vec::new(),
    }
}

/// Octagon cross-section from three boxes (half sizes along the two cross axes):
/// two long rectangles and a square that fills the diagonal edges. The 2nd and 3rd box are
/// shortened by `INSET` per step at both ends so no two caps lie in one plane (z-fighting).
const OCTA: [(f64, f64); 3] = [(0.924, 0.383), (0.383, 0.924), (0.653, 0.653)];
const INSET: f64 = 0.05;

/// Shape generators (Blockbench "shape generator" plugins), expanded into plain cubes:
/// - `rod <name> from x y z to x y z [thick t] [color #rgb] [inflate f]`: one cube from A to B,
///   rotated to point along the line (e.g. bones, spikes, wing fingers)
/// - `sphere <name> at cx cy cz radius r [step s] [color …]`: without step a smooth rounded gem
///   (middle octagon + two smaller caps, 9 cubes); with step octagonal slabs every `step` pixels
/// - `cylinder <name> at x y z radius r height h [axis x|y|z] [color …]`: octagonal prism, `at` = centre of the base
fn parse_shape(t: &mut Toks, kw: &str) -> Result<Vec<CubeStmt>, BfError> {
    let line = t.line;
    let n = name(t, "Name")?;
    let (mut a, mut b, mut at) = (None, None, None);
    let (mut thick, mut radius, mut height, mut step, mut axis) = (1.0, None, None, 0.0, 1usize);
    let (mut color, mut inflate) = (None, 0.0);
    while let Some(k) = t.next() {
        match k {
            "from" => a = Some(t.vec3("from")?),
            "to" => b = Some(t.vec3("to")?),
            "at" => at = Some(t.vec3("at")?),
            "thick" => thick = t.num("thick")?,
            "radius" => radius = Some(t.num("radius")?),
            "height" => height = Some(t.num("height")?),
            "step" => step = t.num("step")?.max(0.1),
            "axis" => {
                axis = match t.word("Achse")? {
                    "x" => 0,
                    "y" => 1,
                    "z" => 2,
                    o => return err(line, format!("Achse «{o}»: x, y oder z")),
                }
            }
            "color" => color = Some(parse_color(t.word("Farbe")?, line)?),
            "inflate" => inflate = t.num("inflate")?,
            o => return err(line, format!("unbekannte {kw}-Option «{o}»")),
        }
    }
    let mut out = Vec::new();
    match kw {
        "rod" => {
            let (Some(a), Some(b)) = (a, b) else { return err(line, "rod braucht from x y z to x y z") };
            let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            if l < 1e-9 {
                return err(line, "rod: from und to sind derselbe Punkt");
            }
            let u = [d[0] / l, d[1] / l, d[2] / l];
            // local +z -> u with R = Rz*Ry*Rx and rz = 0: u = (sin ry cos rx, -sin rx, cos ry cos rx)
            let rx = (-u[1]).asin().to_degrees();
            let ry = u[0].atan2(u[2]).to_degrees();
            let mid = [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, (a[2] + b[2]) / 2.0];
            let mut c = shape_cube(n, [mid[0] - thick / 2.0, mid[1] - thick / 2.0, mid[2] - l / 2.0], [thick, thick, l], color, inflate);
            c.rotation = [round6(rx), round6(ry), 0.0];
            c.pivot = Some(mid);
            out.push(c);
        }
        "sphere" => {
            let (Some(c), Some(r)) = (at, radius) else { return err(line, "sphere braucht at x y z radius r") };
            if step <= 0.0 {
                // rounded gem: full octagon in the middle, narrower octagons as caps
                let mid = 0.58 * r;
                let slabs = [(-mid, mid, r), (mid, r, 0.72 * r), (-r, -mid, 0.72 * r)];
                for (i, (y0, y1, rho)) in slabs.into_iter().enumerate() {
                    for (k, (ha, hb)) in OCTA.iter().enumerate() {
                        let (wx, wz) = (2.0 * rho * ha, 2.0 * rho * hb);
                        let e = INSET * k as f64;
                        out.push(shape_cube(
                            format!("{n}_{i}_{k}"),
                            [c[0] - wx / 2.0, c[1] + y0 + e, c[2] - wz / 2.0],
                            [round6(wx), round6(y1 - y0 - 2.0 * e), round6(wz)],
                            color,
                            inflate,
                        ));
                    }
                }
                return Ok(out);
            }
            let layers = ((2.0 * r) / step).round().max(1.0);
            if layers > 256.0 {
                return err(line, format!("sphere: {layers} Schichten sind zu viele (höchstens 256), step grösser wählen"));
            }
            let layers = layers as usize;
            let h = 2.0 * r / layers as f64;
            for i in 0..layers {
                let ymid = -r + (i as f64 + 0.5) * h;
                let rho = (r * r - ymid * ymid).max(0.0).sqrt();
                if rho < 0.05 {
                    continue;
                }
                for (k, (ha, hb)) in OCTA.iter().enumerate() {
                    let (wx, wz) = (2.0 * rho * ha, 2.0 * rho * hb);
                    let e = INSET * k as f64;
                    out.push(shape_cube(
                        format!("{n}_{i}_{k}"),
                        [c[0] - wx / 2.0, c[1] - r + i as f64 * h + e, c[2] - wz / 2.0],
                        [round6(wx), round6(h - 2.0 * e), round6(wz)],
                        color,
                        inflate,
                    ));
                }
            }
        }
        _ => {
            let (Some(c), Some(r), Some(hh)) = (at, radius, height) else {
                return err(line, "cylinder braucht at x y z radius r height h");
            };
            for (k, (ha, hb)) in OCTA.iter().enumerate() {
                let (p, q) = (2.0 * r * ha, 2.0 * r * hb);
                let e = INSET * k as f64;
                let l = hh - 2.0 * e;
                let (from, size) = match axis {
                    0 => ([c[0] + e, c[1] - p / 2.0, c[2] - q / 2.0], [l, p, q]),
                    2 => ([c[0] - p / 2.0, c[1] - q / 2.0, c[2] + e], [p, q, l]),
                    _ => ([c[0] - p / 2.0, c[1] + e, c[2] - q / 2.0], [p, l, q]),
                };
                out.push(shape_cube(format!("{n}_{k}"), from, size.map(round6), color, inflate));
            }
        }
    }
    Ok(out)
}

fn round6(v: f64) -> f64 {
    (v * 1_000_000.0).round() / 1_000_000.0 + 0.0
}
