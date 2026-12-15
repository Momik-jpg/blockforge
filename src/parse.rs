//! Parser for the `.bf` description language. Line based; `#` starts a comment.
//! Indentation is only for readability: a `cube` belongs to the last `bone` above it.

use std::fmt;

use crate::model::{Channel, LoopMode, Vec3};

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
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    Model(String),
    Texture(u32, u32),
    Bone {
        name: String,
        parent: Option<String>,
        pivot: Vec3,
        rotation: Vec3,
    },
    Cube(CubeStmt),
    Mirror { src: String, dst: String },
    UvAuto,
    Anim {
        name: String,
        length: f64,
        loop_mode: LoopMode,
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
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !s.chars().next().unwrap().is_ascii_digit()
}

fn name(t: &mut Toks, what: &str) -> Result<String, BfError> {
    let n = t.word(what)?;
    if !valid_name(n) {
        return err(
            t.line,
            format!("{what} «{n}» ist ungültig (nur Buchstaben, Ziffern, _; nicht mit Ziffer beginnen)"),
        );
    }
    Ok(n.to_string())
}

pub fn parse(src: &str) -> Result<Vec<Line>, BfError> {
    let mut out = Vec::new();
    for (i, raw) in src.lines().enumerate() {
        let no = i + 1;
        let text = raw.split('#').next().unwrap_or("");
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
                match parsed {
                    Some((w, h)) if w > 0 && h > 0 => Stmt::Texture(w, h),
                    _ => return err(no, format!("Texturgrösse «{s}» ungültig, erwartet z. B. 64x64")),
                }
            }
            "bone" => {
                let n = name(&mut t, "Bone-Name")?;
                let mut parent = None;
                let mut pivot = [0.0; 3];
                let mut rotation = [0.0; 3];
                while let Some(k) = t.next() {
                    match k {
                        "parent" => parent = Some(name(&mut t, "Parent")?),
                        "pivot" => pivot = t.vec3("pivot")?,
                        "rotate" => rotation = t.vec3("rotate")?,
                        other => return err(no, format!("unbekannte Bone-Option «{other}»")),
                    }
                }
                Stmt::Bone { name: n, parent, pivot, rotation }
            }
            "cube" => Stmt::Cube(parse_cube(&mut t)?),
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
                let loop_mode = match t.next() {
                    None | Some("once") => LoopMode::Once,
                    Some("loop") => LoopMode::Loop,
                    Some("hold") => LoopMode::Hold,
                    Some(o) => return err(no, format!("«{o}»: erlaubt sind loop, once, hold")),
                };
                t.done()?;
                Stmt::Anim { name: n, length, loop_mode }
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
            other => return err(no, format!("unbekannter Befehl «{other}»")),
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
            other => return err(line, format!("unbekannte Würfel-Option «{other}»")),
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
        assert_eq!(l[1].stmt, Stmt::Texture(64, 32));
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
        assert_eq!(l[0].stmt, Stmt::Anim { name: "walk".into(), length: 1.0, loop_mode: LoopMode::Loop });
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
    fn mirror_syntax() {
        let l = parse("mirror right_arm -> left_arm").unwrap();
        assert_eq!(l[0].stmt, Stmt::Mirror { src: "right_arm".into(), dst: "left_arm".into() });
        assert!(parse("mirror a b").is_err());
    }
}
