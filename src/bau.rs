//! The `.bau` language: buildings and landscapes as text, one shape per line.
//! `let`, `repeat`, `if`, `part`/`use` and `{…}` come from `expand`, like in `.bf`.

use std::collections::HashMap;
use std::path::Path;

use anyhow::Result;

use crate::blocks::{self, State};
use crate::nbt::{self, Tag};
use crate::noise;
use crate::parse::{err, BfError};
use crate::plan::{Plan, AIR, VOID};
use crate::terrain;

const COMMANDS: &[&str] = &[
    "plan", "block", "put", "box", "cylinder", "cone", "sphere", "line", "roof", "stairs", "door", "tree", "scatter", "copy", "paste", "replace", "clear", "void", "nbt", "loot", "mark", "terrain", "flatten", "road",
    "let", "repeat", "if", "part", "use",
];

type R<T> = Result<T, BfError>;

thread_local! {
    /// how deep `paste` files are nested, so a file that pastes itself ends in an error
    static DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// What a shape is filled with: blocks with weights. `None` = leave the cell as it is.
#[derive(Clone, Debug)]
pub struct Mix {
    parts: Vec<(Option<u16>, f64)>,
    /// random per block instead of quiet patches
    loose: bool,
}

struct Toks<'a> {
    t: Vec<&'a str>,
    i: usize,
    no: usize,
}

impl<'a> Toks<'a> {
    fn next(&mut self) -> Option<&'a str> {
        self.i += 1;
        self.t.get(self.i - 1).copied()
    }
    fn word(&mut self, what: &str) -> R<&'a str> {
        self.next().ok_or_else(|| BfError { line: self.no, msg: format!("{what} fehlt") })
    }
    fn f(&mut self, what: &str) -> R<f64> {
        let w = self.word(what)?;
        w.parse::<f64>().ok().filter(|v| v.is_finite() && v.abs() < 1e6).ok_or_else(|| BfError { line: self.no, msg: format!("{what}: «{w}» ist keine Zahl") })
    }
    fn n(&mut self, what: &str) -> R<i64> {
        Ok(self.f(what)?.round() as i64)
    }
    fn maybe(&mut self, k: &str) -> bool {
        let ok = self.t.get(self.i) == Some(&k);
        self.i += ok as usize;
        ok
    }
    fn is_num(&self) -> bool {
        self.t.get(self.i).is_some_and(|w| w.parse::<f64>().is_ok())
    }
    fn unknown<T>(&self, w: &str, allowed: &[&str]) -> R<T> {
        err(self.no, format!("unbekannte Option «{w}» (erlaubt: {}).{}", allowed.join(", "), crate::did_you_mean(w, allowed.iter().copied())))
    }
}

struct Ctx<'a> {
    p: Plan,
    alias: HashMap<String, String>,
    seed: i64,
    dir: &'a Path,
}

/// Which cells a shape may change.
enum Only {
    Any,
    Air,
    Solid,
    Block(String),
}

/// `.bau` source to a finished plan. `dir` is where `paste` looks for files.
pub fn compile(src: &str, dir: &Path) -> Result<Plan> {
    let lines = crate::expand::expand(src)?;
    let mut ctx: Option<Ctx> = None;
    for l in &lines {
        let mut t = Toks { t: l.text.split_whitespace().collect(), i: 0, no: l.no };
        let kw = t.next().unwrap();
        if kw == "plan" {
            if ctx.is_some() {
                return Ok(err(l.no, "plan steht schon weiter oben")?);
            }
            ctx = Some(header(&mut t, dir)?);
            continue;
        }
        let Some(c) = &mut ctx else {
            return Ok(err(l.no, "zuerst die Zeile plan: plan <name> size <breite> <höhe> <tiefe> [ground n] [seed n]")?);
        };
        c.line(kw, &mut t, &l.text)?;
        if let Some(w) = t.next() {
            return Ok(err(l.no, format!("unerwartetes Wort «{w}»"))?);
        }
    }
    let Some(c) = ctx else { anyhow::bail!("leere .bau: die Zeile «plan <name> size b h t» fehlt") };
    Ok(c.p)
}

fn header<'a>(t: &mut Toks, dir: &'a Path) -> R<Ctx<'a>> {
    let name = t.word("Name")?.to_string();
    let (mut size, mut ground, mut seed) = (None, 0, 1);
    while let Some(w) = t.next() {
        match w {
            "size" => size = Some([t.n("Breite")?, t.n("Höhe")?, t.n("Tiefe")?]),
            "ground" => ground = t.n("ground")?.max(0) as usize,
            "seed" => seed = t.n("seed")?,
            w => return t.unknown(w, &["size", "ground", "seed"]),
        }
    }
    let Some(size) = size else { return err(t.no, "size <breite> <höhe> <tiefe> fehlt") };
    if size.iter().any(|s| *s < 1) {
        return err(t.no, "size muss mindestens 1 1 1 sein");
    }
    let p = Plan::new(&name, size.map(|s| s as usize), ground).map_err(|e| BfError { line: t.no, msg: e.to_string() })?;
    Ok(Ctx { p, alias: HashMap::new(), seed, dir })
}

fn e(no: usize) -> impl Fn(anyhow::Error) -> BfError {
    move |x| BfError { line: no, msg: format!("{x:#}") }
}

const DIRS: [(&str, i64, i64); 4] = [("north", 0, -1), ("east", 1, 0), ("south", 0, 1), ("west", -1, 0)];

impl Ctx<'_> {
    /// y as a number or `~`/`~n` = on top of the highest solid block of that column.
    fn y(&self, t: &mut Toks, x: i64, z: i64) -> R<i64> {
        let w = t.word("y")?;
        let Some(d) = w.strip_prefix('~') else {
            t.i -= 1;
            return t.n("y");
        };
        let d: i64 = if d.is_empty() { 0 } else { d.parse().or_else(|_| err(t.no, format!("«{w}»: erwartet ~ oder ~1, ~-2 …")))? };
        Ok(self.top(x, z).map_or(0, |y| y + 1) + d)
    }

    /// Ground of a column: highest solid block that is not a leaf, log or plant.
    fn top(&self, x: i64, z: i64) -> Option<i64> {
        self.p.surface(x, z, |c| {
            let s = State::parse(&self.p.palette[c as usize]);
            s.solid() && !s.name.ends_with("leaves") && !s.name.ends_with("_log")
        })
    }

    fn pos(&self, t: &mut Toks) -> R<[i64; 3]> {
        let x = t.n("x")?;
        let yi = t.i;
        t.i += 1;
        let z = t.n("z")?;
        let after = t.i;
        t.i = yi;
        let y = self.y(t, x, z)?;
        t.i = after;
        Ok([x, y, z])
    }

    fn state(&self, s: &str, no: usize) -> R<String> {
        let st = State::parse(s);
        if st.ns == "minecraft" && !blocks::known(&st.name) {
            let mut near: Vec<&str> = blocks::names().filter(|n| n.contains(&st.name) || (st.name.len() > 4 && st.name.contains(n) && n.len() > 4)).collect();
            near.sort_by_key(|n| n.len());
            let tip = crate::did_you_mean(&st.name, blocks::names().map(|n| n as &str).chain(self.alias.keys().map(|k| k.as_str())));
            let tip = if tip.is_empty() && !near.is_empty() { format!(" Ähnlich: {}.", near[..near.len().min(4)].join(", ")) } else { tip };
            return err(no, format!("Block «{}» gibt es nicht.{tip} Mod-Blöcke mit Namensraum schreiben (meinmod:stein).", st.name));
        }
        Ok(st.text())
    }

    /// `stone`, `stone*5|andesite*2|-`, `~a|b` (loose), or the name of a `block` line.
    fn mix(&mut self, w: &str, no: usize) -> R<Mix> {
        let w = self.alias.get(w).cloned().unwrap_or_else(|| w.to_string());
        let (loose, body) = match w.strip_prefix('~') {
            Some(b) => (true, b),
            None => (false, w.as_str()),
        };
        let mut parts = Vec::new();
        for q in body.split('|') {
            let (n, k) = match q.rsplit_once('*') {
                Some((n, k)) => (n, k.parse::<f64>().ok().filter(|k| *k > 0.0).ok_or_else(|| BfError { line: no, msg: format!("«{q}»: nach * steht die Menge, z. B. stone*5") })?),
                None => (q, 1.0),
            };
            if n == "-" {
                parts.push((None, k));
            } else if let Some(a) = self.alias.get(n).cloned() {
                // an alias inside a mix keeps its own proportions
                let m = self.mix(&a, no)?;
                let sum: f64 = m.parts.iter().map(|p| p.1).sum();
                parts.extend(m.parts.iter().map(|p| (p.0, p.1 / sum * k)));
            } else {
                let s = self.state(n, no)?;
                parts.push((Some(self.p.id(&s).map_err(e(no))?), k));
            }
        }
        let sum: f64 = parts.iter().map(|p| p.1).sum();
        parts.iter_mut().for_each(|p| p.1 /= sum);
        Ok(Mix { loose: loose || parts.iter().any(|p| p.0.is_none()), parts })
    }

    fn pick(&self, m: &Mix, q: [i64; 3]) -> Option<u16> {
        if m.parts.len() == 1 {
            return m.parts[0].0;
        }
        let r = if m.loose {
            noise::hash(&[q[0], q[1], q[2], self.seed])
        } else {
            // patches a few blocks wide: a wall stays calm instead of turning into a rag rug
            let f = |s: f64, k: i64| noise::noise3([q[0] as f64 / s, q[1] as f64 / (s * 0.65), q[2] as f64 / s], self.seed + k);
            let v = f(5.5, 11) + 0.4 * f(2.3, 12) + 0.12 * (noise::hash(&[q[0], q[1], q[2], self.seed]) * 2.0 - 1.0);
            // roughly even distribution
            0.5 + 0.5 * (v * 1.9).tanh()
        };
        let mut s = 0.0;
        for p in &m.parts {
            s += p.1;
            if r < s {
                return p.0;
            }
        }
        m.parts.last().unwrap().0
    }

    fn put(&mut self, q: [i64; 3], m: &Mix, only: &Only) {
        let c = self.p.get(q[0], q[1], q[2]);
        let ok = match only {
            Only::Any => true,
            Only::Air => Plan::empty(c),
            Only::Solid => !Plan::empty(c),
            Only::Block(b) => !Plan::empty(c) && State::parse(&self.p.palette[c as usize]).text().split('[').next() == Some(b),
        };
        if ok && let Some(id) = self.pick(m, q) {
            self.p.set(q[0], q[1], q[2], id);
            let a = [q[0], q[1] + self.p.ground as i64, q[2]];
            if self.p.inside(a) {
                self.p.data.remove(&a.map(|v| v as usize));
            }
        }
    }

    fn only(&self, t: &mut Toks) -> R<Only> {
        Ok(match t.word("nach only: air, solid oder ein Block")? {
            "air" => Only::Air,
            "solid" => Only::Solid,
            b => Only::Block(self.state(self.alias.get(b).map_or(b, |a| a.as_str()), t.no)?.split('[').next().unwrap().to_string()),
        })
    }

    fn material(&mut self, t: &mut Toks) -> R<Mix> {
        let w = t.word("Block")?;
        self.mix(w, t.no)
    }

    /// Runs `f` over all cells of a box, clipped to the plan.
    fn each(&mut self, a: [i64; 3], b: [i64; 3], mut f: impl FnMut(&mut Self, [i64; 3])) {
        let g = self.p.ground as i64;
        let max = [self.p.size[0] as i64 - 1, self.p.size[1] as i64 - 1 - g, self.p.size[2] as i64 - 1];
        let min = [0, -g, 0];
        let lo = [0, 1, 2].map(|k| a[k].min(b[k]).max(min[k]));
        let hi = [0, 1, 2].map(|k| a[k].max(b[k]).min(max[k]));
        for y in lo[1]..=hi[1] {
            for z in lo[2]..=hi[2] {
                for x in lo[0]..=hi[0] {
                    f(self, [x, y, z]);
                }
            }
        }
    }

    fn line(&mut self, kw: &str, t: &mut Toks, text: &str) -> R<()> {
        let no = t.no;
        match kw {
            "block" => {
                let n = t.word("Name")?.to_string();
                if t.t.get(t.i) == Some(&"=") {
                    t.i += 1;
                }
                if blocks::known(&n) {
                    return err(no, format!("«{n}» ist schon ein Minecraft-Block, einen eigenen Namen wählen"));
                }
                let w = t.word("Block oder Mischung")?;
                self.mix(w, no)?;
                self.alias.insert(n, w.to_string());
            }
            "put" => {
                let q = self.pos(t)?;
                let m = self.material(t)?;
                self.put(q, &m, &Only::Any);
            }
            "box" | "clear" | "void" => {
                let a = self.pos(t)?;
                let b = self.pos(t)?;
                if kw == "void" {
                    self.each(a, b, |s, q| s.p.set(q[0], q[1], q[2], VOID));
                    return Ok(());
                }
                let m = if kw == "clear" { Mix { parts: vec![(Some(AIR), 1.0)], loose: false } } else { self.material(t)? };
                let (mut only, mut hollow, mut mode) = (Only::Any, 0, "");
                while let Some(w) = t.next() {
                    match w {
                        "only" => only = self.only(t)?,
                        "hollow" => {
                            mode = "hollow";
                            hollow = if t.is_num() { t.n("hollow")?.max(1) } else { 1 };
                        }
                        "walls" | "frame" | "corners" => mode = w,
                        w => return t.unknown(w, &["hollow", "walls", "frame", "corners", "only"]),
                    }
                }
                let lo = [0, 1, 2].map(|k| a[k].min(b[k]));
                let hi = [0, 1, 2].map(|k| a[k].max(b[k]));
                self.each(a, b, |s, q| {
                    let edge = |k: usize, w: i64| q[k] - lo[k] < w || hi[k] - q[k] < w;
                    let n = (0..3).filter(|k| edge(*k, 1)).count();
                    let ok = match mode {
                        "hollow" => {
                            // the inside of a hollow box becomes air
                            if (0..3).all(|k| !edge(k, hollow)) {
                                s.p.set(q[0], q[1], q[2], AIR);
                                false
                            } else {
                                true
                            }
                        }
                        "walls" => edge(0, 1) || edge(2, 1),
                        "corners" => edge(0, 1) && edge(2, 1),
                        "frame" => n >= 2,
                        _ => true,
                    };
                    if ok {
                        s.put(q, &m, &only);
                    }
                });
            }
            "cylinder" | "cone" | "sphere" => self.round(kw, t)?,
            "line" => {
                let a = self.pos(t)?;
                let b = self.pos(t)?;
                let m = self.material(t)?;
                let (mut thick, mut only) = (0, Only::Any);
                while let Some(w) = t.next() {
                    match w {
                        "thick" => thick = t.n("thick")?.clamp(1, 32) - 1,
                        "only" => only = self.only(t)?,
                        w => return t.unknown(w, &["thick", "only"]),
                    }
                }
                let n = (0..3).map(|k| (a[k] - b[k]).abs()).max().unwrap().min(8192);
                for i in 0..=n {
                    let q = [0, 1, 2].map(|k| (a[k] as f64 + (b[k] - a[k]) as f64 * i as f64 / n.max(1) as f64).round() as i64);
                    let lo = thick / 2;
                    self.each(q.map(|v| v - lo), q.map(|v| v - lo + thick), |s, q| s.put(q, &m, &only));
                }
            }
            "roof" => self.roof(t)?,
            "stairs" => self.stairs(t)?,
            "door" => {
                let q = self.pos(t)?;
                let f = t.word("Richtung (north, east, south, west)")?;
                let n = t.word("Türblock, z. B. oak_door")?;
                let hinge = if t.maybe("right") { "right" } else { "left" };
                if !DIRS.iter().any(|d| d.0 == f) {
                    return err(no, format!("«{f}» ist keine Himmelsrichtung"));
                }
                if !n.ends_with("_door") {
                    return err(no, format!("«{n}» ist keine Tür"));
                }
                for (dy, half) in [(0, "lower"), (1, "upper")] {
                    let m = self.mix(&format!("{n}[facing={f},half={half},hinge={hinge},open=false,powered=false]"), no)?;
                    self.put([q[0], q[1] + dy, q[2]], &m, &Only::Any);
                }
            }
            "tree" => {
                let q = self.pos(t)?;
                let kind = t.word("Baumart")?.to_string();
                let h = if t.is_num() { t.n("Höhe")? } else { 0 };
                self.tree(q, &kind, h, no)?;
            }
            "scatter" => {
                let (x0, z0, x1, z1) = (t.n("x0")?, t.n("z0")?, t.n("x1")?, t.n("z1")?);
                let what = t.word("Block oder tree")?;
                let tree = if what == "tree" { Some(t.word("Baumart")?.to_string()) } else { None };
                let m = if tree.is_none() { Some(self.mix(what, no)?) } else { None };
                let (mut dens, mut on, mut slope, mut gap) = (0.1, None, 99, if tree.is_some() { 4 } else { 0 });
                while let Some(w) = t.next() {
                    match w {
                        "density" => dens = t.f("density")?.clamp(0.0, 1.0),
                        "on" => {
                            let b = t.word("Blöcke nach on")?;
                            let mut v = Vec::new();
                            for q in b.split('|') {
                                v.push(self.state(q, no)?.split('[').next().unwrap().to_string());
                            }
                            on = Some(v);
                        }
                        "slope" => slope = t.n("slope")?,
                        "gap" => gap = t.n("gap")?.clamp(0, 64),
                        w => return t.unknown(w, &["density", "on", "slope", "gap"]),
                    }
                }
                let mut placed: Vec<(i64, i64)> = Vec::new();
                for z in z0.min(z1).max(0)..=z0.max(z1).min(self.p.size[2] as i64 - 1) {
                    for x in x0.min(x1).max(0)..=x0.max(x1).min(self.p.size[0] as i64 - 1) {
                        if noise::hash(&[x, z, self.seed, no as i64, 77]) >= dens {
                            continue;
                        }
                        let Some(y) = self.top(x, z) else { continue };
                        // water, plants or buildings above: leave the column alone
                        if !Plan::empty(self.p.get(x, y + 1, z)) {
                            continue;
                        }
                        let here = State::parse(&self.p.palette[self.p.get(x, y, z) as usize]);
                        if on.as_ref().is_some_and(|l| !l.contains(&format!("{}:{}", here.ns, here.name))) {
                            continue;
                        }
                        let steep = DIRS.iter().filter_map(|d| self.top(x + d.1, z + d.2)).map(|o| (o - y).abs()).max().unwrap_or(0);
                        if steep > slope || placed.iter().any(|p| (p.0 - x).abs() < gap && (p.1 - z).abs() < gap) {
                            continue;
                        }
                        placed.push((x, z));
                        match (&tree, &m) {
                            (Some(k), _) => self.tree([x, y + 1, z], k, 0, no)?,
                            (_, Some(m)) => self.put([x, y + 1, z], m, &Only::Any),
                            _ => {}
                        }
                    }
                }
            }
            "copy" => {
                let a = self.pos(t)?;
                let b = self.pos(t)?;
                if !t.maybe("to") {
                    return err(no, "erwartet: copy x y z x y z to x y z");
                }
                let to = self.pos(t)?;
                let c = self.p.crop(a, b).map_err(e(no))?;
                self.place(c, to, t)?;
            }
            "paste" => {
                let f = t.word("Datei")?;
                if !t.maybe("at") {
                    return err(no, "erwartet: paste datei at x y z");
                }
                let to = self.pos(t)?;
                let deep = DEPTH.with(|d| d.replace(d.get() + 1));
                let o = if deep > 8 { Err(anyhow::anyhow!("paste zu tief verschachtelt (Datei fügt sich selbst ein?)")) } else { crate::plan::load(&self.dir.join(f)) };
                DEPTH.with(|d| d.set(deep));
                self.place(o.map_err(e(no))?, to, t)?;
            }
            "replace" => {
                let a = t.word("Block")?;
                let a = self.alias.get(a).map_or(a.to_string(), |x| x.clone());
                if !t.maybe("with") {
                    return err(no, "erwartet: replace <block> with <block>");
                }
                let m = self.material(t)?;
                let (lo, hi) = if t.maybe("in") { (self.pos(t)?, self.pos(t)?) } else { ([0, -(self.p.ground as i64), 0], self.p.size.map(|v| v as i64)) };
                for q in a.split('|') {
                    let b = Only::Block(self.state(q.split('*').next().unwrap(), no)?.split('[').next().unwrap().to_string());
                    self.each(lo, hi, |s, q| s.put(q, &m, &b));
                }
            }
            "nbt" | "loot" => {
                let q = self.pos(t)?;
                let tag = if kw == "loot" {
                    let l = t.word("Loot-Tabelle")?;
                    Tag::map([("LootTable", Tag::s(if l.contains(':') { l.into() } else { format!("minecraft:{l}") }))])
                } else {
                    t.i = t.t.len();
                    let Some(a) = text.find('{') else { return err(no, "nbt x y z {…}") };
                    nbt::snbt(&text[a..]).map_err(e(no))?
                };
                let a = [q[0], q[1] + self.p.ground as i64, q[2]];
                if !self.p.inside(a) || Plan::empty(self.p.raw(a)) {
                    return err(no, format!("bei {} {} {} steht kein Block", q[0], q[1], q[2]));
                }
                self.p.data.insert(a.map(|v| v as usize), tag);
            }
            "mark" => {
                let n = t.word("Name")?.to_string();
                let q = self.pos(t)?;
                self.p.marks.push((n, q));
            }
            "terrain" => {
                let o = self.terrain_opts(t)?;
                terrain::fill(&mut self.p, &o).map_err(e(no))?;
            }
            "flatten" => {
                let (x0, z0, x1, z1) = (t.n("x0")?, t.n("z0")?, t.n("x1")?, t.n("z1")?);
                let (mut y, mut soft) = (None, 6);
                while let Some(w) = t.next() {
                    match w {
                        "y" => y = Some(t.n("y")?),
                        "soft" => soft = t.n("soft")?.clamp(0, 64),
                        w => return t.unknown(w, &["y", "soft"]),
                    }
                }
                self.flatten([x0.min(x1), z0.min(z1), x0.max(x1), z0.max(z1)], y, soft);
            }
            "road" => {
                let mut pts = Vec::new();
                while t.is_num() {
                    pts.push((t.f("x")?, t.f("z")?));
                }
                if pts.len() < 2 {
                    return err(no, "road braucht mindestens zwei Punkte: road x z x z … <block> [width n]");
                }
                let m = self.material(t)?;
                let width = if t.maybe("width") { t.f("width")?.clamp(1.0, 64.0) } else { 3.0 };
                self.road(&pts, &m, width);
            }
            o => return err(no, format!("unbekannter Befehl «{o}».{} Erlaubt: {}", crate::did_you_mean(o, COMMANDS.iter().copied()), COMMANDS.join(" "))),
        }
        Ok(())
    }

    fn place(&mut self, o: Plan, to: [i64; 3], t: &mut Toks) -> R<()> {
        let (mut q, mut mir) = (0, None);
        while let Some(w) = t.next() {
            match w {
                "rotate" => {
                    let g = t.n("rotate")?;
                    if g % 90 != 0 {
                        return err(t.no, "rotate geht nur in Schritten von 90 Grad");
                    }
                    q = (g / 90) as i32;
                }
                "mirror" => {
                    mir = Some(match t.word("x oder z")? {
                        "x" => true,
                        "z" => false,
                        w => return err(t.no, format!("mirror «{w}»: x oder z")),
                    })
                }
                w => return t.unknown(w, &["rotate", "mirror"]),
            }
        }
        let o = if q != 0 || mir.is_some() { o.turned(q, mir).map_err(e(t.no))? } else { o };
        self.p.paste(&o, to).map_err(e(t.no))
    }

    fn round(&mut self, kw: &str, t: &mut Toks) -> R<()> {
        let c = [t.f("x")?, 0.0, 0.0];
        // centre may lie between two blocks (10.5), so read it as numbers; ~ works for whole x/z
        let yi = t.i;
        t.i += 1;
        let z = t.f("z")?;
        let after = t.i;
        let y = if t.t[yi].starts_with('~') {
            t.i = yi;
            self.y(t, c[0].round() as i64, z.round() as i64)? as f64
        } else {
            t.i = yi;
            t.f("y")?
        };
        t.i = after;
        let c = [c[0], y, z];
        let (mut r, mut r2, mut h, mut hollow, mut axis, mut only, mut m) = (None, None, None, 0.0, 1usize, Only::Any, None);
        let (mut above, mut below) = (f64::MIN, f64::MAX);
        while let Some(w) = t.next() {
            match w {
                "radius" => {
                    r = Some(t.f("radius")?);
                    if t.is_num() {
                        r2 = Some(t.f("zweiter Radius")?);
                    }
                }
                "height" => h = Some(t.f("height")?),
                "hollow" => hollow = if t.is_num() { t.f("hollow")? } else { 1.0 },
                "axis" => {
                    let w = t.word("Achse")?;
                    axis = ["x", "y", "z"].iter().position(|a| *a == w).ok_or_else(|| BfError { line: t.no, msg: format!("axis «{w}»: x, y oder z") })?;
                }
                "above" => above = t.f("above")?,
                "below" => below = t.f("below")?,
                "only" => only = self.only(t)?,
                w if m.is_none() => m = Some(self.mix(w, t.no)?),
                w => return t.unknown(w, &["radius", "height", "hollow", "axis", "above", "below", "only"]),
            }
        }
        let Some(m) = m else { return err(t.no, "Block fehlt") };
        let Some(r) = r.filter(|r| *r > 0.0 && *r <= 1024.0) else { return err(t.no, "radius fehlt (grösser als 0)") };
        let r2 = r2.unwrap_or(r).clamp(0.1, 1024.0);
        let h = match (kw, h) {
            ("sphere", _) => 0.0,
            (_, Some(h)) if h > 0.0 => h.min(2048.0),
            _ => return err(t.no, "height fehlt (grösser als 0)"),
        };
        let reach = r.max(r2).ceil();
        let (a, b): ([f64; 3], [f64; 3]) = if kw == "sphere" {
            ([c[0] - r, c[1] - r2, c[2] - r], [c[0] + r, c[1] + r2, c[2] + r])
        } else {
            let mut a = c.map(|v| v - reach);
            let mut b = c.map(|v| v + reach);
            a[axis] = c[axis];
            b[axis] = c[axis] + h - 1.0;
            (a, b)
        };
        let (u, v) = [(1, 2), (0, 2), (0, 1)][axis];
        self.each(a.map(|v| v.floor() as i64), b.map(|v| v.ceil() as i64), |s, q| {
            let d = [0, 1, 2].map(|k| q[k] as f64 - c[k]);
            if (q[1] as f64) < above || q[1] as f64 > below {
                return;
            }
            // distance relative to the radius; a third of a block extra makes round outlines smoother
            let level = |sub: f64| -> bool {
                let (r, r2) = (r - sub + 0.3, r2 - sub + 0.3);
                if r <= 0.0 || r2 <= 0.0 {
                    return false;
                }
                match kw {
                    "sphere" => (d[0] / r).powi(2) + (d[1] / r2).powi(2) + (d[2] / r).powi(2) <= 1.0,
                    "cylinder" => (d[u] / r).powi(2) + (d[v] / r2).powi(2) <= 1.0,
                    _ => {
                        let k = 1.0 - d[axis] / h;
                        (d[u] / r).powi(2) + (d[v] / r2).powi(2) <= k * k
                    }
                }
            };
            if !level(0.0) {
                return;
            }
            if hollow > 0.0 && level(hollow) {
                s.p.set(q[0], q[1], q[2], AIR);
                return;
            }
            s.put(q, &m, &only);
        });
        Ok(())
    }

    fn exists(&self, n: &str, what: &str, no: usize) -> R<()> {
        self.state(n, no).map(|_| ()).map_err(|x| BfError { line: no, msg: format!("{what}: {}", x.msg) })
    }

    fn roof(&mut self, t: &mut Toks) -> R<()> {
        let no = t.no;
        let (x0, y, z0, x1, z1) = (t.n("x0")?, t.n("y")?, t.n("z0")?, t.n("x1")?, t.n("z1")?);
        let base = t.word("Material mit Treppe und Stufe, z. B. dark_oak")?.to_string();
        let (mut axis, mut over, mut gable, mut trim, mut hip) = (if (x1 - x0).abs() >= (z1 - z0).abs() { "x" } else { "z" }, 1, None, None, false);
        while let Some(w) = t.next() {
            match w {
                "axis" => axis = t.word("x oder z")?,
                "over" => over = t.n("over")?.clamp(0, 8),
                "gable" => gable = Some(self.material(t)?),
                "trim" => trim = Some(t.word("Material")?.to_string()),
                "hip" => hip = true,
                w => return t.unknown(w, &["axis", "over", "gable", "trim", "hip"]),
            }
        }
        if !matches!(axis, "x" | "z") {
            return err(no, "axis x oder axis z");
        }
        let trim = trim.unwrap_or(base.clone());
        for b in [&base, &trim] {
            self.exists(&format!("{b}_stairs"), "roof", no)?;
            self.exists(&format!("{b}_slab"), "roof", no)?;
        }
        let (x0, x1, z0, z1) = (x0.min(x1) - over, x0.max(x1) + over, z0.min(z1) - over, z0.max(z1) + over);
        let stair = |c: &mut Self, b: &str, f: &str| c.mix(&format!("{b}_stairs[facing={f}]"), no);
        if hip {
            let mut i = 0;
            loop {
                let (a, b, c, d) = (x0 + i, x1 - i, z0 + i, z1 - i);
                if a > b || c > d {
                    break;
                }
                if a == b || c == d {
                    let m = self.mix(&format!("{trim}_slab[type=bottom]"), no)?;
                    self.each([a, y + i, c], [b, y + i, d], |s, q| s.put(q, &m, &Only::Any));
                    break;
                }
                let b_ = if i == 0 { &trim } else { &base };
                for (f, p, q) in [("south", [a, c], [b, c]), ("north", [a, d], [b, d]), ("east", [a, c], [a, d]), ("west", [b, c], [b, d])] {
                    let m = stair(self, b_, f)?;
                    self.each([p[0], y + i, p[1]], [q[0], y + i, q[1]], |s, q| s.put(q, &m, &Only::Any));
                }
                for (x, z, f, sh) in [(a, c, "south", "outer_left"), (b, c, "south", "outer_right"), (a, d, "north", "outer_right"), (b, d, "north", "outer_left")] {
                    let m = self.mix(&format!("{trim}_stairs[facing={f},shape={sh}]"), no)?;
                    self.put([x, y + i, z], &m, &Only::Any);
                }
                i += 1;
            }
            return Ok(());
        }
        // u runs along the ridge, v across it
        let (u0, u1, v0, v1) = if axis == "x" { (x0, x1, z0, z1) } else { (z0, z1, x0, x1) };
        let at = |u: i64, y: i64, v: i64| if axis == "x" { [u, y, v] } else { [v, y, u] };
        let (low, high) = if axis == "x" { ("south", "north") } else { ("east", "west") };
        let mut i = 0;
        while v0 + i <= v1 - i {
            let (a, b) = (v0 + i, v1 - i);
            if let Some(g) = &gable {
                for u in [u0 + over, u1 - over] {
                    let g = g.clone();
                    for v in a + 1..b {
                        self.put(at(u, y + i, v), &g, &Only::Air);
                    }
                }
            }
            if a == b {
                let m = self.mix(&format!("{trim}_slab[type=bottom]"), no)?;
                self.each(at(u0, y + i, a), at(u1, y + i, a), |s, q| s.put(q, &m, &Only::Any));
                break;
            }
            for (v, f) in [(a, low), (b, high)] {
                let edge = i == 0 || b - a == 1;
                let m = stair(self, if edge { &trim } else { &base }, f)?;
                let r = stair(self, &trim, f)?;
                for u in u0..=u1 {
                    let rim = u == u0 || u == u1;
                    self.put(at(u, y + i, v), if rim { &r } else { &m }, &Only::Any);
                }
            }
            i += 1;
        }
        Ok(())
    }

    fn stairs(&mut self, t: &mut Toks) -> R<()> {
        let no = t.no;
        let q = self.pos(t)?;
        let f = t.word("Richtung nach oben (north, east, south, west)")?;
        let Some(d) = DIRS.iter().find(|d| d.0 == f) else { return err(no, format!("«{f}» ist keine Himmelsrichtung")) };
        let (mut count, mut width, mut fill, mut m) = (0, 1, None, None);
        while let Some(w) = t.next() {
            match w {
                "count" => count = t.n("count")?.clamp(1, 512),
                "width" => width = t.n("width")?.clamp(1, 64),
                "fill" => fill = Some(self.material(t)?),
                w if m.is_none() => m = Some(self.mix(&format!("{w}{}[facing={f}]", if w.ends_with("_stairs") { "" } else { "_stairs" }), no)?),
                w => return t.unknown(w, &["count", "width", "fill"]),
            }
        }
        let Some(m) = m else { return err(no, "Treppenblock fehlt, z. B. stone_brick") };
        if count == 0 {
            return err(no, "count (Anzahl Stufen) fehlt");
        }
        for i in 0..count {
            for k in 0..width {
                // width grows to the right hand of the direction of travel
                let c = [q[0] + d.1 * i - d.2 * k, q[1] + i, q[2] + d.2 * i + d.1 * k];
                self.put(c, &m, &Only::Any);
                if let Some(fl) = &fill {
                    for y in q[1]..c[1] {
                        self.put([c[0], y, c[2]], fl, &Only::Any);
                    }
                }
                // head room
                for y in 1..=3 {
                    if !Plan::empty(self.p.get(c[0], c[1] + y, c[2])) {
                        self.p.set(c[0], c[1] + y, c[2], AIR);
                    }
                }
            }
        }
        Ok(())
    }

    fn tree(&mut self, q: [i64; 3], kind: &str, h: i64, no: usize) -> R<()> {
        let wood = match kind {
            "oak" | "birch" | "spruce" | "jungle" | "acacia" | "dark_oak" | "cherry" | "mangrove" | "pale_oak" => kind,
            "pine" => "spruce",
            "dead" => "oak",
            o => return err(no, format!("Baumart «{o}» unbekannt (oak birch spruce pine jungle acacia dark_oak cherry mangrove pale_oak dead)")),
        };
        let seed = self.seed;
        let r = |k: i64| noise::hash(&[q[0], q[2], seed, k, 5]);
        let tall = matches!(kind, "spruce" | "pine" | "jungle");
        let h = if h > 0 { h.min(48) } else { (if tall { 8.0 } else { 5.0 } + r(1) * if tall { 5.0 } else { 3.0 }) as i64 };
        let log = self.mix(&format!("{wood}_log[axis=y]"), no)?;
        let leaf = self.mix(&format!("{wood}_leaves[persistent=true]"), no)?;
        let salt = r(9);
        let top = q[1] + h - 1;
        let disc = |s: &mut Self, y: i64, rad: f64, cx: i64, cz: i64| {
            let n = rad.ceil() as i64;
            for z in -n..=n {
                for x in -n..=n {
                    let d = ((x * x + z * z) as f64).sqrt();
                    let edge = d > rad - 0.8 && noise::hash(&[q[0] + cx + x, y, q[2] + cz + z, (salt * 1e6) as i64]) < 0.3;
                    if d <= rad + 0.25 && !edge {
                        s.put([q[0] + cx + x, y, q[2] + cz + z], &leaf, &Only::Air);
                    }
                }
            }
        };
        match kind {
            "dead" => {}
            "spruce" | "pine" => {
                let low = q[1] + if kind == "pine" { h / 2 } else { 2 };
                let mut k = 0;
                let mut y = top + 1;
                while y >= low {
                    let f = (top + 1 - y) as f64;
                    let rad = if k == 0 { 0.0 } else { (f * 0.42).min(h as f64 * 0.3) + if k % 2 == 0 { 0.0 } else { 0.9 } };
                    disc(self, y, rad, 0, 0);
                    k += 1;
                    y -= 1;
                }
            }
            "acacia" => {
                let (dx, dz) = [(2, 0), (-2, 0), (0, 2), (0, -2)][(r(3) * 4.0) as usize % 4];
                for i in 0..2 {
                    self.put([q[0] + dx / 2 * i, top + i, q[2] + dz / 2 * i], &log, &Only::Any);
                }
                disc(self, top + 1, 3.2, dx / 2, dz / 2);
                disc(self, top + 2, 1.8, dx / 2, dz / 2);
            }
            _ => {
                let w = if kind == "dark_oak" || kind == "cherry" { 3.4 } else { 2.4 };
                for (dy, k) in [(-2, 1.0), (-1, 1.0), (0, 0.75), (1, 0.45)] {
                    disc(self, top + dy, w * k + r(20 + dy) * 0.6, 0, 0);
                }
            }
        }
        for y in q[1]..=top {
            self.put([q[0], y, q[2]], &log, &Only::Any);
        }
        if kind == "dead" {
            for i in 0..3 {
                let d = DIRS[((r(i) * 4.0) as usize + i as usize) % 4];
                let ax = if d.1 != 0 { "x" } else { "z" };
                let m = self.mix(&format!("{wood}_log[axis={ax}]"), no)?;
                self.put([q[0] + d.1, top - i, q[2] + d.2], &m, &Only::Air);
            }
        }
        // grass under a trunk turns into dirt, as in the game
        let below = self.p.get(q[0], q[1] - 1, q[2]);
        if !Plan::empty(below) && self.p.palette[below as usize].starts_with("minecraft:grass_block") {
            let d = self.mix("dirt", no)?;
            self.put([q[0], q[1] - 1, q[2]], &d, &Only::Any);
        }
        Ok(())
    }

    /// Ground height of a column, unless something is built there.
    fn wild(&self, x: i64, z: i64) -> Option<i64> {
        const GROUND: [&str; 34] = [
            "grass_block", "dirt", "coarse_dirt", "rooted_dirt", "podzol", "mycelium", "dirt_path", "mud", "clay", "sand", "red_sand", "gravel", "stone", "andesite", "diorite", "granite", "tuff", "calcite", "deepslate",
            "basalt", "blackstone", "snow_block", "ice", "packed_ice", "moss_block", "sandstone", "red_sandstone", "terracotta", "netherrack", "end_stone", "soul_sand", "soul_soil", "mossy_cobblestone", "magma_block",
        ];
        let y = self.top(x, z)?;
        let s = State::parse(&self.p.palette[self.p.get(x, y, z) as usize]);
        // coloured terracotta is what mesas are made of
        let ok = GROUND.contains(&s.name.as_str()) || (s.name.ends_with("_terracotta") && !s.name.contains("glazed"));
        ok.then_some(y)
    }

    /// Moves the ground of a column to height `to`, keeping its layers. Buildings stay.
    fn column(&mut self, x: i64, z: i64, to: i64) {
        let Some(y) = self.wild(x, z) else { return };
        let g = -(self.p.ground as i64);
        let h = self.p.size[1] as i64 + g;
        if to == y || to < g {
            return;
        }
        let below: Vec<u16> = (0..5).map(|i| self.p.get(x, y - i, z)).filter(|c| !Plan::empty(*c)).collect();
        for q in y.min(to) + 1..=h {
            // everything above the new ground goes (plants, old hill)
            self.p.set(x, q, z, AIR);
        }
        for q in y.min(to)..=to {
            let d = (to - q) as usize;
            if let Some(c) = below.get(d).or(below.last()) {
                self.p.set(x, q, z, *c);
            }
        }
        for (d, c) in below.iter().enumerate() {
            self.p.set(x, to - d as i64, z, *c);
        }
    }

    fn flatten(&mut self, r: [i64; 4], y: Option<i64>, soft: i64) {
        let mut tops = Vec::new();
        for z in r[1]..=r[3] {
            for x in r[0]..=r[2] {
                tops.extend(self.wild(x, z));
            }
        }
        tops.sort();
        let Some(mid) = y.or(tops.get(tops.len() / 2).copied()) else { return };
        for z in (r[1] - soft).max(0)..=(r[3] + soft).min(self.p.size[2] as i64 - 1) {
            for x in (r[0] - soft).max(0)..=(r[2] + soft).min(self.p.size[0] as i64 - 1) {
                let dx = (r[0] - x).max(x - r[2]).max(0) as f64;
                let dz = (r[1] - z).max(z - r[3]).max(0) as f64;
                let d = (dx * dx + dz * dz).sqrt() / (soft as f64 + 1.0);
                if d >= 1.0 {
                    continue;
                }
                let Some(t) = self.wild(x, z) else { continue };
                let k = 1.0 - d * d * (3.0 - 2.0 * d);
                self.column(x, z, (t as f64 + (mid - t) as f64 * k).round() as i64);
            }
        }
    }

    fn road(&mut self, pts: &[(f64, f64)], m: &Mix, width: f64) {
        // heights along the way, smoothed, so the road neither jumps nor cuts deep
        let mut way: Vec<(f64, f64, f64)> = Vec::new();
        for w in pts.windows(2) {
            let n = ((w[1].0 - w[0].0).hypot(w[1].1 - w[0].1) * 2.0).ceil().clamp(1.0, 8192.0);
            for i in 0..=(n as usize) {
                let k = i as f64 / n;
                // a slight sway makes it look walked, not drawn
                let s = noise::fbm2(way.len() as f64 / 24.0, 3.0, 2, self.seed + 9) * width * 0.6 * (std::f64::consts::PI * k).sin();
                let l = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1).max(1e-9);
                let (nx, nz) = (-(w[1].1 - w[0].1) / l, (w[1].0 - w[0].0) / l);
                let (x, z) = (w[0].0 + (w[1].0 - w[0].0) * k + nx * s, w[0].1 + (w[1].1 - w[0].1) * k + nz * s);
                if let Some(y) = self.wild(x.round() as i64, z.round() as i64) {
                    way.push((x, z, y as f64));
                }
            }
        }
        let hs: Vec<f64> = (0..way.len()).map(|i| {
            let r = &way[i.saturating_sub(12)..(i + 13).min(way.len())];
            r.iter().map(|p| p.2).sum::<f64>() / r.len() as f64
        }).collect();
        let mut best: HashMap<(i64, i64), (f64, f64)> = HashMap::new();
        let r = width / 2.0 + 2.0;
        for (p, h) in way.iter().zip(&hs) {
            for z in (p.1 - r).floor() as i64..=(p.1 + r).ceil() as i64 {
                for x in (p.0 - r).floor() as i64..=(p.0 + r).ceil() as i64 {
                    let d = (x as f64 - p.0).hypot(z as f64 - p.1);
                    let b = best.entry((x, z)).or_insert((f64::MAX, 0.0));
                    if d < b.0 {
                        *b = (d, *h);
                    }
                }
            }
        }
        let mut cells: Vec<_> = best.into_iter().filter(|(_, b)| b.0 <= r).collect();
        cells.sort_by_key(|c| c.0);
        for ((x, z), (d, h)) in cells {
            let Some(t) = self.wild(x, z) else { continue };
            let k = ((r - d) / 2.0).clamp(0.0, 1.0);
            self.column(x, z, (t as f64 + (h - t as f64) * k).round() as i64);
            // ragged edge
            if d <= width / 2.0 - 0.6 * noise::hash(&[x, z, self.seed, 4]) + 0.3 && let Some(y) = self.wild(x, z) {
                self.put([x, y, z], m, &Only::Any);
                self.p.set(x, y + 1, z, AIR);
            }
        }
    }

    fn terrain_opts(&mut self, t: &mut Toks) -> R<terrain::Opts> {
        let kind = t.word("Landschaft")?;
        let mut o = terrain::Opts::preset(kind).ok_or_else(|| BfError {
            line: t.no,
            msg: format!("Landschaft «{kind}» unbekannt ({}).{}", terrain::KINDS.join(" "), crate::did_you_mean(kind, terrain::KINDS.iter().copied())),
        })?;
        o.seed = self.seed;
        while let Some(w) = t.next() {
            match w {
                "seed" => o.seed = t.n("seed")?,
                "base" => o.base = t.f("base")?,
                "height" => o.height = t.f("height")?,
                "scale" => o.scale = t.f("scale")?.max(2.0),
                "erosion" => o.erosion = t.f("erosion")?.clamp(0.0, 10.0),
                "sea" => o.sea = Some(t.n("sea")?),
                "dry" => o.sea = None,
                "caves" => o.caves = if t.is_num() { t.f("caves")?.clamp(0.0, 1.0) } else { 0.5 },
                "snow" => o.snow = Some(t.n("snow")?),
                "file" => {
                    let f = t.word("Bilddatei")?;
                    o.map = Some(crate::texture::Texture::load_png(&self.dir.join(f)).map_err(e(t.no))?);
                }
                "top" | "under" | "rock" | "steep" | "beach" | "fluid" => {
                    let b = t.word("Block")?;
                    let b = self.alias.get(b).cloned().unwrap_or(b.into());
                    for q in b.split('|') {
                        self.state(q.split('*').next().unwrap(), t.no)?;
                    }
                    o.layers.insert(w.into(), b);
                }
                w => return t.unknown(w, &["seed", "base", "height", "scale", "erosion", "sea", "dry", "caves", "snow", "file", "top", "under", "rock", "steep", "beach", "fluid"]),
            }
        }
        Ok(o)
    }
}

/// Options of a single `terrain …` line.
pub fn terrain_line(line: &str) -> Result<terrain::Opts> {
    let p = Plan::new("t", [1, 1, 1], 0)?;
    let mut c = Ctx { p, alias: HashMap::new(), seed: 1, dir: Path::new(".") };
    Ok(c.terrain_opts(&mut Toks { t: line.split_whitespace().collect(), i: 1, no: 1 })?)
}

/// Block names and shares (sum 1) of a mix text; used by the terrain.
pub fn weights(text: &str) -> Vec<(String, f64)> {
    let v: Vec<(String, f64)> = text
        .split('|')
        .map(|q| match q.rsplit_once('*') {
            Some((n, k)) => (n.to_string(), k.parse().unwrap_or(1.0)),
            None => (q.to_string(), 1.0),
        })
        .collect();
    let s: f64 = v.iter().map(|x| x.1).sum();
    v.into_iter().map(|(n, k)| (n, k / s)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(s: &str) -> Plan {
        compile(s, Path::new(".")).unwrap()
    }

    fn name(p: &Plan, x: i64, y: i64, z: i64) -> String {
        match p.get(x, y, z) {
            VOID => "-".into(),
            c => p.palette[c as usize].trim_start_matches("minecraft:").into(),
        }
    }

    #[test]
    fn boxes_and_shapes() {
        let p = c("plan t size 9 9 9 ground 1\nbox 0 -1 0 8 -1 8 stone\nbox 1 0 1 7 4 7 oak_planks hollow\nclear 4 1 1 4 2 1\ndoor 4 1 1 north oak_door\nsphere 4 6 4 radius 1 gold_block");
        assert_eq!(name(&p, 0, -1, 0), "stone");
        assert_eq!(name(&p, 1, 0, 1), "oak_planks");
        assert_eq!(name(&p, 3, 2, 3), "air");
        assert_eq!(name(&p, 0, 0, 0), "-");
        assert!(name(&p, 4, 2, 1).contains("half=upper"));
        assert_eq!(name(&p, 4, 7, 4), "gold_block");
    }

    #[test]
    fn a_roof_closes_and_rises_to_the_ridge() {
        let p = c("plan t size 11 10 9\nroof 1 0 1 9 7 spruce axis x gable stone_bricks");
        assert_eq!(name(&p, 5, 0, 0), "spruce_stairs[facing=south]");
        assert_eq!(name(&p, 5, 0, 8), "spruce_stairs[facing=north]");
        assert_eq!(name(&p, 5, 4, 4), "spruce_slab[type=bottom]");
        assert_eq!(name(&p, 1, 2, 4), "stone_bricks");
        let h = c("plan t size 11 10 9\nroof 1 0 1 9 7 spruce hip");
        assert!(name(&h, 0, 0, 0).contains("outer_left"));
    }

    #[test]
    fn loops_mixes_and_surface_height() {
        let p = c("plan t size 20 12 20 seed 4\nblock boden = stone*3|andesite\nbox 0 0 0 19 2 19 boden\nrepeat i 0 3\nput {i*4} ~ 5 torch\nend\nbox 0 5 0 19 5 19 ~stone|-");
        assert!((0..4).all(|i| name(&p, i * 4, 3, 5) == "torch"));
        let n = |b: &str| p.cells[..1200].iter().filter(|c| p.palette[**c as usize].ends_with(b)).count();
        assert!(n(":andesite") > 100 && n(":andesite") < 600, "{}", n(":andesite"));
    }

    #[test]
    fn errors_help() {
        let m = |s: &str| compile(s, Path::new(".")).unwrap_err().to_string();
        assert!(m("plan t size 3 3 3\nput 0 0 0 ston").contains("stone"));
        assert!(m("plan t size 3 3 3\nbxo 0 0 0").contains("Meintest du «box»"));
        assert!(m("put 0 0 0 stone").contains("plan"));
        assert!(m("plan t size 3 3 3\nbox 0 0 0 1 1 1 stone hollw").contains("hollow"));
        assert!(m("plan t size 3 3 3\nput 0 0").starts_with("Zeile 2"));
    }
}
