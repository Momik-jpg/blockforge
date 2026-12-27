//! A building plan: a box of Minecraft blocks. Reads and writes structure files (`.nbt`),
//! Sponge schematics (`.schem`) and JSON plans (run-length coded, also gzipped).

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use anyhow::{anyhow, bail, ensure, Result};
use serde_json::{json, Value};

use crate::blocks::{Shape, State};
use crate::nbt::{self, Tag};

/// Cell the plan does not touch: whatever the world has there stays.
pub const VOID: u16 = u16::MAX;
pub const AIR: u16 = 0;
pub const MAX_CELLS: usize = 64 << 20;
/// `DataVersion` of Minecraft 1.20.1; newer versions upgrade such files themselves.
pub const DATA_VERSION: i32 = 3465;

#[derive(Clone, Debug, PartialEq)]
pub struct Plan {
    pub name: String,
    /// x (east), y (up), z (south)
    pub size: [usize; 3],
    /// layers below y = 0 (cellar, foundation)
    pub ground: usize,
    pub cells: Vec<u16>,
    pub palette: Vec<String>,
    index: HashMap<String, u16>,
    /// block entity data per cell (chest loot, signs …)
    pub data: BTreeMap<[usize; 3], Tag>,
    pub marks: Vec<(String, [i64; 3])>,
}

impl Plan {
    pub fn new(name: &str, size: [usize; 3], ground: usize) -> Result<Plan> {
        ensure!(size.iter().all(|s| *s >= 1 && *s <= 2048), "Grösse {}x{}x{} liegt nicht in 1..2048", size[0], size[1], size[2]);
        let n = size[0].saturating_mul(size[1]).saturating_mul(size[2]);
        ensure!(n <= MAX_CELLS, "{}x{}x{} Blöcke sind zu viele (höchstens {MAX_CELLS})", size[0], size[1], size[2]);
        ensure!(ground < size[1], "ground {ground} muss kleiner als die Höhe {} sein", size[1]);
        let mut p = Plan { name: name.into(), size, ground, cells: vec![VOID; n], palette: vec![], index: HashMap::new(), data: BTreeMap::new(), marks: vec![] };
        p.id("minecraft:air")?;
        Ok(p)
    }

    /// Palette number of a block state (added when new).
    pub fn id(&mut self, state: &str) -> Result<u16> {
        let full = State::parse(state).text();
        if let Some(i) = self.index.get(&full) {
            return Ok(*i);
        }
        ensure!(self.palette.len() < VOID as usize, "mehr als {} verschiedene Blockzustände", VOID);
        let i = self.palette.len() as u16;
        self.palette.push(full.clone());
        self.index.insert(full, i);
        Ok(i)
    }

    pub fn states(&self) -> Vec<State> {
        self.palette.iter().map(|p| State::parse(p)).collect()
    }

    /// Index for array coordinates (y counted from the lowest layer).
    pub fn at(&self, x: usize, y: usize, z: usize) -> usize {
        (y * self.size[2] + z) * self.size[0] + x
    }

    pub fn inside(&self, p: [i64; 3]) -> bool {
        (0..3).all(|k| p[k] >= 0 && p[k] < self.size[k] as i64)
    }

    /// Array coordinates; outside = VOID.
    pub fn raw(&self, p: [i64; 3]) -> u16 {
        if self.inside(p) { self.cells[self.at(p[0] as usize, p[1] as usize, p[2] as usize)] } else { VOID }
    }

    /// Plan coordinates (y = 0 is the floor one stands on).
    pub fn get(&self, x: i64, y: i64, z: i64) -> u16 {
        self.raw([x, y + self.ground as i64, z])
    }

    pub fn set(&mut self, x: i64, y: i64, z: i64, id: u16) {
        let p = [x, y + self.ground as i64, z];
        if self.inside(p) {
            let i = self.at(p[0] as usize, p[1] as usize, p[2] as usize);
            self.cells[i] = id;
        }
    }

    pub fn empty(id: u16) -> bool {
        id == AIR || id == VOID
    }

    /// Highest non-empty y of a column (plan coordinates), optionally only blocks `ok` accepts.
    pub fn surface(&self, x: i64, z: i64, ok: impl Fn(u16) -> bool) -> Option<i64> {
        (0..self.size[1] as i64).rev().find(|y| {
            let c = self.raw([x, *y, z]);
            !Plan::empty(c) && ok(c)
        }).map(|y| y - self.ground as i64)
    }

    pub fn count(&self) -> usize {
        self.cells.iter().filter(|c| !Plan::empty(**c)).count()
    }

    /// Blocks by amount, most frequent first.
    pub fn stats(&self) -> Vec<(String, usize)> {
        let mut n = vec![0usize; self.palette.len()];
        for c in &self.cells {
            if !Plan::empty(*c) {
                n[*c as usize] += 1;
            }
        }
        let mut by: BTreeMap<String, usize> = BTreeMap::new();
        for (i, k) in n.iter().enumerate().filter(|(_, k)| **k > 0) {
            *by.entry(self.palette[i].split('[').next().unwrap().trim_start_matches("minecraft:").into()).or_default() += k;
        }
        let mut v: Vec<_> = by.into_iter().collect();
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }

    /// Which neighbours (n, e, s, w) a fence, wall or pane at `p` (array coordinates) connects to.
    pub fn connections(&self, states: &[State], p: [i64; 3]) -> [bool; 4] {
        let me = &states[self.raw(p) as usize];
        let mut out = [false; 4];
        for (k, (d, n)) in [([0, 0, -1], "north"), ([1, 0, 0], "east"), ([0, 0, 1], "south"), ([-1, 0, 0], "west")].into_iter().enumerate() {
            let v = me.prop(n);
            if !v.is_empty() {
                out[k] = v != "false" && v != "none";
                continue;
            }
            let c = self.raw([p[0] + d[0], p[1], p[2] + d[2]]);
            if Plan::empty(c) {
                continue;
            }
            let o = &states[c as usize];
            let (a, b) = (me.shape(), o.shape());
            let gate = b == Shape::Gate && (matches!(o.prop("facing"), "north" | "south") == (d[0] != 0));
            out[k] = match a {
                Shape::Fence => (b == Shape::Fence && (me.name.contains("nether") == o.name.contains("nether"))) || gate || (o.solid() && !o.name.ends_with("leaves")),
                Shape::Wall => matches!(b, Shape::Wall | Shape::Pane) || gate || (o.solid() && !o.name.ends_with("leaves")),
                Shape::Pane => matches!(b, Shape::Pane | Shape::Wall) || (o.solid() && !o.name.ends_with("leaves")),
                _ => false,
            };
        }
        out
    }

    /// Writes the connections of fences, walls and panes into their block states, so a plan looks
    /// right however it is placed.
    pub fn connect(&mut self) -> Result<usize> {
        let states = self.states();
        let mut new = Vec::new();
        for y in 0..self.size[1] {
            for z in 0..self.size[2] {
                for x in 0..self.size[0] {
                    let i = self.at(x, y, z);
                    let c = self.cells[i];
                    if Plan::empty(c) {
                        continue;
                    }
                    let s = &states[c as usize];
                    let kind = s.shape();
                    // mod blocks may not have these properties: leave them alone
                    if s.ns != "minecraft" || !matches!(kind, Shape::Fence | Shape::Wall | Shape::Pane) || !s.prop("north").is_empty() {
                        continue;
                    }
                    let p = [x as i64, y as i64, z as i64];
                    let con = self.connections(&states, p);
                    let mut t = s.clone();
                    let above = self.raw([p[0], p[1] + 1, p[2]]);
                    let covered = !Plan::empty(above) && states[above as usize].solid();
                    for (k, d) in ["north", "east", "south", "west"].into_iter().enumerate() {
                        let v = match (kind, con[k]) {
                            (Shape::Wall, true) => if covered { "tall" } else { "low" },
                            (Shape::Wall, false) => "none",
                            (_, true) => "true",
                            _ => "false",
                        };
                        t.props.insert(d.into(), v.into());
                    }
                    if kind == Shape::Wall {
                        let line = con == [true, false, true, false] || con == [false, true, false, true];
                        let post = !line || (!Plan::empty(above) && !covered);
                        t.props.insert("up".into(), post.to_string());
                    }
                    new.push((i, self.id(&t.text())?));
                }
            }
        }
        // only now, so every block still saw its neighbours' first state
        for (i, id) in &new {
            self.cells[*i] = *id;
        }
        Ok(new.len())
    }

    /// Copies `o` so that its corner lands on `to` (plan coordinates). VOID cells change nothing.
    pub fn paste(&mut self, o: &Plan, to: [i64; 3]) -> Result<()> {
        let map: Vec<u16> = o.palette.iter().map(|s| self.id(s)).collect::<Result<_>>()?;
        for y in 0..o.size[1] {
            for z in 0..o.size[2] {
                for x in 0..o.size[0] {
                    let c = o.cells[o.at(x, y, z)];
                    if c == VOID {
                        continue;
                    }
                    let q = [to[0] + x as i64, to[1] + y as i64 - o.ground as i64, to[2] + z as i64];
                    self.set(q[0], q[1], q[2], map[c as usize]);
                    let a = [q[0], q[1] + self.ground as i64, q[2]];
                    if self.inside(a) {
                        let k = a.map(|v| v as usize);
                        self.data.remove(&k);
                        if let Some(t) = o.data.get(&[x, y, z]) {
                            self.data.insert(k, t.clone());
                        }
                    }
                }
            }
        }
        Ok(())
    }

    /// Cut-out box (plan coordinates, both corners included).
    pub fn crop(&self, a: [i64; 3], b: [i64; 3]) -> Result<Plan> {
        let lo = [0, 1, 2].map(|k| a[k].min(b[k]));
        let hi = [0, 1, 2].map(|k| a[k].max(b[k]));
        let size = [0, 1, 2].map(|k| (hi[k] - lo[k] + 1) as usize);
        let mut p = Plan::new(&self.name, size, 0)?;
        p.palette = self.palette.clone();
        p.index = self.index.clone();
        for y in 0..size[1] {
            for z in 0..size[2] {
                for x in 0..size[0] {
                    let q = [lo[0] + x as i64, lo[1] + y as i64, lo[2] + z as i64];
                    let i = p.at(x, y, z);
                    p.cells[i] = self.get(q[0], q[1], q[2]);
                    let k = [q[0], q[1] + self.ground as i64, q[2]];
                    if self.inside(k) && let Some(t) = self.data.get(&k.map(|v| v as usize)) {
                        p.data.insert([x, y, z], t.clone());
                    }
                }
            }
        }
        Ok(p)
    }

    /// Mirrored (`x` or `z` axis) and then turned clockwise by quarter turns; block states follow.
    pub fn turned(&self, quarters: i32, mirror: Option<bool>) -> Result<Plan> {
        let q = quarters.rem_euclid(4);
        let [w, h, d] = self.size;
        let size = if q % 2 == 1 { [d, h, w] } else { [w, h, d] };
        let mut p = Plan::new(&self.name, size, self.ground)?;
        let mut ids = Vec::new();
        for s in &self.palette {
            let mut s = State::parse(s);
            if let Some(x) = mirror {
                s.mirror(x);
            }
            s.rotate(q);
            ids.push(p.id(&s.text())?);
        }
        let to = |x: usize, y: usize, z: usize| -> [usize; 3] {
            let (x, z) = match mirror {
                Some(true) => (w - 1 - x, z),
                Some(false) => (x, d - 1 - z),
                None => (x, z),
            };
            match q {
                1 => [d - 1 - z, y, x],
                2 => [w - 1 - x, y, d - 1 - z],
                3 => [z, y, w - 1 - x],
                _ => [x, y, z],
            }
        };
        for y in 0..h {
            for z in 0..d {
                for x in 0..w {
                    let c = self.cells[self.at(x, y, z)];
                    if c != VOID {
                        let [a, b, e] = to(x, y, z);
                        let i = p.at(a, b, e);
                        p.cells[i] = ids[c as usize];
                    }
                }
            }
        }
        p.data = self.data.iter().map(|(k, v)| (to(k[0], k[1], k[2]), v.clone())).collect();
        let g = self.ground as i64;
        p.marks = self
            .marks
            .iter()
            .filter(|(_, m)| self.inside([m[0], m[1] + g, m[2]]))
            .map(|(n, m)| {
                let t = to(m[0] as usize, (m[1] + g) as usize, m[2] as usize);
                (n.clone(), [t[0] as i64, t[1] as i64 - g, t[2] as i64])
            })
            .collect();
        Ok(p)
    }
}

/// Loads a plan by its content: `.bau` source, `.nbt`, `.schem` or a JSON plan.
pub fn load(path: &Path) -> Result<Plan> {
    let bytes = crate::sandbox::read(path)?;
    let stem = path.file_name().and_then(|f| f.to_str()).unwrap_or("plan").split('.').next().unwrap_or("plan").to_string();
    if path.extension().is_some_and(|e| e == "bau") {
        let src = String::from_utf8(bytes).map_err(|_| anyhow!("{} ist kein UTF-8-Text", path.display()))?;
        return crate::bau::compile(&src, path.parent().unwrap_or(Path::new(".")));
    }
    let raw = nbt::inflate(&bytes)?;
    let r = if raw.first() == Some(&b'{') { from_json(&serde_json::from_slice(&raw)?, &stem) } else { from_nbt(&nbt::read(&raw)?, &stem) };
    r.map_err(|e| anyhow!("{}: {e:#}", path.display()))
}

fn from_nbt(t: &Tag, name: &str) -> Result<Plan> {
    let t = t.get("Schematic").unwrap_or(t);
    if t.get("Width").is_some() {
        return from_schem(t, name);
    }
    let size = t.get("size").and_then(|s| s.vec3()).ok_or_else(|| anyhow!("weder Minecraft-Struktur (size, palette, blocks) noch Sponge-Schematic"))?;
    ensure!(size.iter().all(|s| (1..=2048).contains(s)), "Grösse {size:?} unbrauchbar");
    let mut p = Plan::new(name, size.map(|v| v as usize), 0)?;
    let pal = t.get("palette").or_else(|| t.get("palettes").and_then(|l| l.list().first())).ok_or_else(|| anyhow!("palette fehlt"))?;
    let mut ids = Vec::new();
    for e in pal.list() {
        let mut s = State::parse(e.get("Name").and_then(|n| n.str()).unwrap_or("minecraft:air"));
        if let Some(Tag::Map(m)) = e.get("Properties") {
            s.props = m.iter().filter_map(|(k, v)| Some((k.clone(), v.str()?.to_string()))).collect();
        }
        ids.push(if s.name == "structure_void" { VOID } else { p.id(&s.text())? });
    }
    for b in t.get("blocks").map(|b| b.list()).unwrap_or(&[]) {
        let pos = b.get("pos").and_then(|v| v.vec3()).ok_or_else(|| anyhow!("Block ohne pos"))?;
        let st = b.get("state").and_then(|v| v.int()).and_then(|i| ids.get(i as usize)).ok_or_else(|| anyhow!("Block ohne gültigen state"))?;
        ensure!(p.inside(pos), "Block {pos:?} liegt ausserhalb der Grösse {size:?}");
        let k = pos.map(|v| v as usize);
        let i = p.at(k[0], k[1], k[2]);
        p.cells[i] = *st;
        if let Some(n) = b.get("nbt") {
            p.data.insert(k, n.clone());
        }
    }
    Ok(p)
}

fn from_schem(t: &Tag, name: &str) -> Result<Plan> {
    let dim = |k: &str| t.get(k).and_then(|v| v.int()).map(|v| (v as i16) as u16 as usize).ok_or_else(|| anyhow!("{k} fehlt"));
    let size = [dim("Width")?, dim("Height")?, dim("Length")?];
    let mut p = Plan::new(name, size, 0)?;
    // version 3 keeps the block parts in their own compound
    let b = t.get("Blocks").unwrap_or(t);
    let Some(Tag::Map(pal)) = b.get("Palette") else { bail!("Palette fehlt") };
    let mut ids = HashMap::new();
    for (s, v) in pal {
        let i = p.id(s)?;
        ids.insert(v.int().unwrap_or(-1), if State::parse(s).name == "structure_void" { VOID } else { i });
    }
    let Some(Tag::Bytes(data)) = b.get("BlockData").or_else(|| b.get("Data")) else { bail!("BlockData fehlt") };
    let mut it = data.iter().map(|v| *v as u8);
    for i in 0..p.cells.len() {
        let (mut v, mut sh) = (0i64, 0);
        loop {
            let Some(c) = it.next() else { bail!("BlockData endet zu früh") };
            ensure!(sh < 35, "BlockData beschädigt");
            v |= ((c & 0x7f) as i64) << sh;
            sh += 7;
            if c & 0x80 == 0 {
                break;
            }
        }
        p.cells[i] = *ids.get(&v).ok_or_else(|| anyhow!("BlockData nennt unbekannte Nummer {v}"))?;
    }
    for e in b.get("BlockEntities").map(|b| b.list()).unwrap_or(&[]) {
        if let Some(pos) = e.get("Pos").and_then(|v| v.vec3()).filter(|q| p.inside(*q)) {
            let mut m: Vec<(String, Tag)> = match e.get("Data").unwrap_or(e) {
                Tag::Map(m) => m.iter().filter(|(k, _)| k != "Pos" && k != "Id").cloned().collect(),
                _ => vec![],
            };
            if let Some(id) = e.get("Id") {
                m.push(("id".into(), id.clone()));
            }
            p.data.insert(pos.map(|v| v as usize), Tag::Map(m));
        }
    }
    Ok(p)
}

/// JSON plan: `size`, `ground`, `palette`, `runs` ([number, count, …], -1 = leave the world as it
/// is, order x, then z, then y). The German keys `gr`, `unten`, `lauf`, `marken` are read too.
fn from_json(v: &Value, stem: &str) -> Result<Plan> {
    let key = |a: &str, b: &str| v.get(a).or_else(|| v.get(b)).cloned();
    let size: Vec<usize> = serde_json::from_value(key("size", "gr").ok_or_else(|| anyhow!("size fehlt"))?)?;
    ensure!(size.len() == 3, "size braucht drei Zahlen");
    let ground = key("ground", "unten").and_then(|g| g.as_u64()).unwrap_or(0) as usize;
    let name = key("name", "id").and_then(|n| n.as_str().map(String::from)).unwrap_or(stem.into());
    // the German plans store width, full height, depth
    let mut p = Plan::new(&name, [size[0], size[1], size[2]], ground)?;
    let pal: Vec<String> = serde_json::from_value(key("palette", "palette").ok_or_else(|| anyhow!("palette fehlt"))?)?;
    let ids: Vec<u16> = pal.iter().map(|s| p.id(s)).collect::<Result<_>>()?;
    let runs: Vec<i64> = serde_json::from_value(key("runs", "lauf").ok_or_else(|| anyhow!("runs fehlt"))?)?;
    let mut i = 0;
    for r in runs.chunks(2) {
        let (c, n) = (r[0], r.get(1).copied().unwrap_or(0).max(0) as usize);
        let id = if c < 0 { VOID } else { *ids.get(c as usize).ok_or_else(|| anyhow!("runs nennt unbekannte Nummer {c}"))? };
        ensure!(n <= p.cells.len() - i, "runs ist länger als die Grösse {size:?} erlaubt");
        p.cells[i..i + n].fill(id);
        i += n;
    }
    ensure!(i == p.cells.len(), "runs füllt {i} von {} Blöcken", p.cells.len());
    if let Some(m) = key("marks", "marken").as_ref().and_then(|m| m.as_object()) {
        for (n, l) in m {
            for q in l.as_array().into_iter().flatten() {
                if let Ok(q) = serde_json::from_value::<[i64; 3]>(q.clone()) {
                    p.marks.push((n.clone(), q));
                }
            }
        }
    }
    if let Some(m) = v.get("nbt").and_then(|m| m.as_object()) {
        for (k, t) in m {
            let q: Vec<i64> = k.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            let Some(t) = t.as_str().filter(|t| t.starts_with('{') && q.len() == 3) else { continue };
            let a = [q[0], q[1] + ground as i64, q[2]];
            if p.inside(a) && let Ok(tag) = nbt::snbt(t) {
                p.data.insert(a.map(|v| v as usize), tag);
            }
        }
    }
    Ok(p)
}

fn block_entity(state: &str, t: &Tag) -> Tag {
    let mut t = t.clone();
    if let Tag::Map(m) = &mut t && !m.iter().any(|e| e.0 == "id") {
        let s = State::parse(state);
        let id = match s.name.as_str() {
            n if n.ends_with("hanging_sign") => "hanging_sign".to_string(),
            n if n.ends_with("_sign") => "sign".into(),
            n if n.ends_with("_bed") => "bed".into(),
            n if n.ends_with("_banner") => "banner".into(),
            n if n.ends_with("shulker_box") => "shulker_box".into(),
            "spawner" => "mob_spawner".into(),
            n => n.into(),
        };
        m.push(("id".into(), Tag::s(format!("{}:{id}", s.ns))));
    }
    t
}

/// Minecraft structure file (`/place template`, structure blocks, world generation).
pub fn to_nbt(p: &Plan) -> Result<Vec<u8>> {
    let mut p = p.clone();
    p.connect()?;
    let used: std::collections::BTreeSet<u16> = p.cells.iter().copied().filter(|c| *c != VOID).collect();
    let map: HashMap<u16, i32> = used.iter().enumerate().map(|(i, c)| (*c, i as i32)).collect();
    let palette = used
        .iter()
        .map(|c| {
            let s = State::parse(&p.palette[*c as usize]);
            let mut m = vec![("Name".to_string(), Tag::s(format!("{}:{}", s.ns, s.name)))];
            if !s.props.is_empty() {
                m.push(("Properties".into(), Tag::Map(s.props.iter().map(|(k, v)| (k.clone(), Tag::s(v))).collect())));
            }
            Tag::Map(m)
        })
        .collect();
    let mut blocks = Vec::new();
    for y in 0..p.size[1] {
        for z in 0..p.size[2] {
            for x in 0..p.size[0] {
                let c = p.cells[p.at(x, y, z)];
                if c == VOID {
                    continue;
                }
                let mut b = vec![
                    ("pos".to_string(), Tag::List([x, y, z].map(|v| Tag::Int(v as i32)).to_vec())),
                    ("state".into(), Tag::Int(map[&c])),
                ];
                if let Some(t) = p.data.get(&[x, y, z]) {
                    b.push(("nbt".into(), block_entity(&p.palette[c as usize], t)));
                }
                blocks.push(Tag::Map(b));
            }
        }
    }
    let root = Tag::map([
        ("DataVersion", Tag::Int(DATA_VERSION)),
        ("size", Tag::List(p.size.map(|v| Tag::Int(v as i32)).to_vec())),
        ("palette", Tag::List(palette)),
        ("blocks", Tag::List(blocks)),
        ("entities", Tag::List(vec![])),
    ]);
    nbt::write(&root, "")
}

/// Sponge schematic version 2, as WorldEdit and FAWE load it.
pub fn to_schem(p: &Plan) -> Result<Vec<u8>> {
    let mut p = p.clone();
    p.connect()?;
    let void = p.id("minecraft:structure_void")?;
    let mut data = Vec::with_capacity(p.cells.len());
    for c in &p.cells {
        let mut v = if *c == VOID { void } else { *c } as u32;
        while v > 0x7f {
            data.push((v as u8 | 0x80) as i8);
            v >>= 7;
        }
        data.push(v as i8);
    }
    let ents = p
        .data
        .iter()
        .map(|(k, t)| {
            let st = &p.palette[p.cells[p.at(k[0], k[1], k[2])] as usize % p.palette.len()];
            let Tag::Map(m) = block_entity(st, t) else { return Tag::Map(vec![]) };
            let mut o = vec![("Pos".to_string(), Tag::Ints(k.map(|v| v as i32).to_vec()))];
            o.extend(m.into_iter().map(|(k, v)| (if k == "id" { "Id".into() } else { k }, v)));
            Tag::Map(o)
        })
        .collect();
    let root = Tag::map([
        ("Version", Tag::Int(2)),
        ("DataVersion", Tag::Int(DATA_VERSION)),
        ("Width", Tag::Short(p.size[0] as i16)),
        ("Height", Tag::Short(p.size[1] as i16)),
        ("Length", Tag::Short(p.size[2] as i16)),
        ("PaletteMax", Tag::Int(p.palette.len() as i32)),
        ("Palette", Tag::Map(p.palette.iter().enumerate().map(|(i, s)| (s.clone(), Tag::Int(i as i32))).collect())),
        ("BlockData", Tag::Bytes(data)),
        ("BlockEntities", Tag::List(ents)),
    ]);
    nbt::write(&root, "Schematic")
}

pub fn to_json(p: &Plan) -> Value {
    let mut runs: Vec<i64> = Vec::new();
    for c in &p.cells {
        let c = if *c == VOID { -1 } else { *c as i64 };
        let n = runs.len();
        if n >= 2 && runs[n - 2] == c {
            runs[n - 1] += 1;
        } else {
            runs.extend([c, 1]);
        }
    }
    let mut marks: BTreeMap<&str, Vec<[i64; 3]>> = BTreeMap::new();
    for (n, m) in &p.marks {
        marks.entry(n).or_default().push(*m);
    }
    let nbt: BTreeMap<String, String> = p.data.iter().map(|(k, t)| (format!("{},{},{}", k[0], k[1] as i64 - p.ground as i64, k[2]), t.text())).collect();
    json!({ "name": p.name, "size": p.size, "ground": p.ground, "palette": p.palette, "runs": runs, "marks": marks, "nbt": nbt })
}

/// Writes by extension: `.nbt`, `.schem`, `.json` or `.json.gz`.
pub fn save(p: &Plan, path: &Path) -> Result<()> {
    let n = path.to_string_lossy().to_lowercase();
    let b = if n.ends_with(".nbt") {
        to_nbt(p)?
    } else if n.ends_with(".schem") {
        to_schem(p)?
    } else if n.ends_with(".json.gz") {
        nbt::gzip(&serde_json::to_vec(&to_json(p))?)?
    } else if n.ends_with(".json") {
        serde_json::to_vec(&to_json(p))?
    } else {
        bail!("{}: Endung .nbt, .schem, .json oder .json.gz erwartet", path.display())
    };
    crate::sandbox::write(path, b)
}

/// Data pack files that let Minecraft 1.20.1+ place the plan during world generation.
pub fn worldgen(modid: &str, id: &str, biomes: &str, spacing: u32, sink: i64) -> Vec<(String, Value)> {
    let full = format!("{modid}:{id}");
    let biomes = if biomes.contains(',') { json!(biomes.split(',').map(|b| b.trim()).collect::<Vec<_>>()) } else { json!(biomes) };
    // a stable salt per structure, so two structures never share their grid
    let salt = (crate::noise::hash(&full.bytes().map(|b| b as i64).collect::<Vec<_>>()) * 2e9) as i64;
    vec![
        (
            format!("data/{modid}/worldgen/template_pool/{id}.json"),
            json!({ "fallback": "minecraft:empty", "elements": [{ "weight": 1, "element": {
                "element_type": "minecraft:single_pool_element", "location": full, "projection": "rigid", "processors": "minecraft:empty" } }] }),
        ),
        (
            format!("data/{modid}/worldgen/structure/{id}.json"),
            json!({ "type": "minecraft:jigsaw", "biomes": biomes, "step": "surface_structures", "spawn_overrides": {}, "terrain_adaptation": "beard_thin",
                "start_pool": full, "size": 1, "start_height": { "absolute": -sink }, "project_start_to_heightmap": "WORLD_SURFACE_WG",
                "max_distance_from_center": 80, "use_expansion_hack": false }),
        ),
        (
            format!("data/{modid}/worldgen/structure_set/{id}.json"),
            json!({ "structures": [{ "structure": full, "weight": 1 }], "placement": {
                "type": "minecraft:random_spread", "spacing": spacing.max(2), "separation": (spacing.max(2) / 2).max(1).min(spacing.max(2) - 1), "salt": salt } }),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn small() -> Plan {
        let mut p = Plan::new("t", [3, 4, 5], 1).unwrap();
        let s = p.id("stone").unwrap();
        let st = p.id("oak_stairs[facing=east]").unwrap();
        let f = p.id("oak_fence").unwrap();
        p.set(0, 0, 2, f);
        let c = p.id("chest[facing=north]").unwrap();
        for x in 0..3 {
            for z in 0..5 {
                p.set(x, -1, z, s);
            }
        }
        p.set(0, 0, 0, st);
        p.set(1, 0, 2, f);
        p.set(2, 0, 2, s);
        p.set(0, 1, 4, c);
        p.set(1, 1, 1, AIR);
        p.data.insert([0, 2, 4], nbt::snbt("{LootTable:\"minecraft:chests/igloo_chest\"}").unwrap());
        p
    }

    fn same(a: &Plan, b: &Plan) {
        assert_eq!(a.size, b.size);
        for (x, y) in a.cells.iter().zip(&b.cells) {
            let n = |p: &Plan, c: u16| if c == VOID { "-".into() } else { p.palette[c as usize].clone() };
            assert_eq!(n(a, *x), n(b, *y));
        }
    }

    #[test]
    fn formats_round_trip() {
        let mut p = small();
        p.connect().unwrap();
        assert!(p.palette.iter().any(|s| s == "minecraft:oak_fence[east=true,north=false,south=false,west=true]"));
        let a = from_nbt(&nbt::read(&to_nbt(&p).unwrap()).unwrap(), "t").unwrap();
        same(&p, &a);
        assert_eq!(a.data[&[0, 2, 4]].get("id").and_then(|t| t.str()), Some("minecraft:chest"));
        let b = from_nbt(&nbt::read(&to_schem(&p).unwrap()).unwrap(), "t").unwrap();
        same(&p, &b);
        assert_eq!(b.data[&[0, 2, 4]].get("LootTable").and_then(|t| t.str()), Some("minecraft:chests/igloo_chest"));
        let c = from_json(&to_json(&p), "t").unwrap();
        same(&p, &c);
        assert_eq!(c.ground, 1);
        assert_eq!(c.data, p.data);
    }

    #[test]
    fn four_turns_and_two_mirrors_are_identity() {
        let p = small();
        same(&p, &p.turned(1, None).unwrap().turned(3, None).unwrap());
        same(&p, &p.turned(0, Some(true)).unwrap().turned(0, Some(true)).unwrap());
        let t = p.turned(1, None).unwrap();
        // the north-west corner goes to the north-east one, facing east becomes south
        assert_eq!(t.palette[t.get(4, 0, 0) as usize], "minecraft:oak_stairs[facing=south]");
        assert!(t.data.contains_key(&[0, 2, 0]));
    }

    #[test]
    fn broken_plans_are_errors() {
        assert!(from_json(&json!({"size": [2, 2, 2], "palette": ["stone"], "runs": [0, 9]}), "x").is_err());
        assert!(from_json(&json!({"size": [2, 2, 2], "palette": ["stone"], "runs": [3, 8]}), "x").is_err());
        assert!(from_nbt(&nbt::snbt("{size:[1,1,1],palette:[{Name:\"minecraft:stone\"}],blocks:[{pos:[0,0,5],state:0}]}").unwrap(), "x").is_err());
        assert!(Plan::new("x", [2048, 2048, 2048], 0).is_err());
    }
}
