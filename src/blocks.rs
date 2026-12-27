//! What blockforge knows about Minecraft blocks: average colours of the vanilla blocks
//! (`data/blocks.txt`), shapes derived from the block name and state, and light.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::texture::Texture;

const TABLE: &str = include_str!("../data/blocks.txt");

type Rgb = [u8; 3];

/// top, side, bottom colour of every vanilla block
fn table() -> &'static HashMap<&'static str, [Rgb; 3]> {
    static T: OnceLock<HashMap<&'static str, [Rgb; 3]>> = OnceLock::new();
    T.get_or_init(|| {
        TABLE
            .lines()
            .filter_map(|l| {
                let mut t = l.split_whitespace();
                let n = t.next()?;
                let c: Vec<Rgb> = t.filter_map(hex).collect();
                let up = *c.first()?;
                let side = c.get(1).copied().unwrap_or(up);
                Some((n, [up, side, c.get(2).copied().unwrap_or(if c.len() == 2 { side } else { up })]))
            })
            .collect()
    })
}

fn hex(s: &str) -> Option<Rgb> {
    let v = u32::from_str_radix(s, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

/// Is this a vanilla block name (without `minecraft:`)?
pub fn known(name: &str) -> bool {
    matches!(name, "air" | "cave_air" | "void_air" | "structure_void") || table().contains_key(name)
}

pub fn names() -> impl Iterator<Item = &'static str> {
    table().keys().copied()
}

/// The vanilla block whose colour is closest, among full opaque blocks that fit a build.
pub fn nearest(c: Rgb, only: &[String]) -> &'static str {
    static FULL: OnceLock<Vec<(&'static str, Rgb)>> = OnceLock::new();
    let full = FULL.get_or_init(|| {
        const NO: [&str; 24] = ["infested", "command", "structure", "jigsaw", "spawner", "_ore", "shulker", "waxed", "glazed", "barrier", "bedrock", "sponge", "tnt", "redstone_block", "frosted", "sand", "gravel", "powder", "ice", "magma", "pumpkin", "leaves", "test", "vault"];
        let mut v: Vec<(&str, Rgb)> = table()
            .iter()
            .filter(|(n, _)| !NO.iter().any(|x| n.contains(x)))
            .filter(|(n, _)| ["_concrete", "_wool", "_terracotta", "terracotta", "_planks", "stone", "bricks", "_block", "deepslate", "andesite", "diorite", "granite", "basalt", "prismarine", "calcite", "tuff", "_tiles"].iter().any(|k| n.ends_with(k)))
            .filter(|(n, _)| State::parse(n).shape() == Shape::Full)
            .map(|(n, c)| (*n, c[1]))
            .collect();
        v.sort();
        v
    });
    let lab = |c: Rgb| {
        let f = c.map(|v| (v as f64 / 255.0).powf(2.2));
        let y = 0.21 * f[0] + 0.72 * f[1] + 0.07 * f[2];
        let l = y.cbrt();
        [l * 100.0, (f[0].cbrt() - l) * 130.0, (l - f[2].cbrt()) * 70.0]
    };
    let a = lab(c);
    // blocks the user names count even if they are not in the usual selection (sand, ice, ore, glass …)
    let own: Vec<(&'static str, Rgb)> = only.iter().filter_map(|o| table().get_key_value(o.as_str())).map(|(n, c)| (*n, c[1])).collect();
    (if own.is_empty() { full } else { &own })
        .iter()
        .min_by(|x, y| {
            let d = |c: Rgb| lab(c).iter().zip(&a).map(|(p, q)| (p - q).powi(2)).sum::<f64>();
            d(x.1).total_cmp(&d(y.1))
        })
        .map_or("stone", |x| x.0)
}

/// `ns:name[key=value,…]`
#[derive(Clone, Debug, PartialEq, Default)]
pub struct State {
    pub ns: String,
    pub name: String,
    pub props: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Air,
    Full,
    Fluid,
    Plant,
    Slab,
    Stairs,
    Fence,
    Gate,
    Wall,
    Pane,
    Door,
    Trapdoor,
    Carpet,
    Snow,
    /// ladder, vine, wall sign, wall torch …: flat on the wall behind it
    OnWall,
    Torch,
    Lantern,
    Chain,
    Plate,
    Small,
    Chest,
    Bed,
}

impl State {
    pub fn parse(s: &str) -> State {
        let (n, p) = match s.split_once('[') {
            Some((n, p)) => (n, p.trim_end_matches(']')),
            None => (s, ""),
        };
        let (ns, name) = n.split_once(':').unwrap_or(("minecraft", n));
        let props = p.split(',').filter_map(|kv| kv.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect();
        State { ns: ns.trim().into(), name: name.trim().into(), props }
    }

    pub fn text(&self) -> String {
        let p: Vec<String> = self.props.iter().map(|(k, v)| format!("{k}={v}")).collect();
        let p = if p.is_empty() { String::new() } else { format!("[{}]", p.join(",")) };
        format!("{}:{}{p}", self.ns, self.name)
    }

    pub fn prop(&self, k: &str) -> &str {
        self.props.get(k).map_or("", |v| v.as_str())
    }

    pub fn shape(&self) -> Shape {
        let n = self.name.as_str();
        let end = |l: &[&str]| l.iter().any(|e| n.ends_with(e));
        let is = |l: &[&str]| l.contains(&n);
        if is(&["air", "cave_air", "void_air", "structure_void", "light", "barrier"]) {
            Shape::Air
        } else if is(&["water", "lava", "bubble_column"]) {
            Shape::Fluid
        } else if end(&["_slab"]) {
            if self.prop("type") == "double" { Shape::Full } else { Shape::Slab }
        } else if end(&["_stairs"]) {
            Shape::Stairs
        } else if end(&["_fence_gate"]) {
            Shape::Gate
        } else if end(&["_fence"]) {
            Shape::Fence
        } else if end(&["_wall_torch", "_wall_sign", "_wall_hanging_sign", "_wall_banner", "_wall_fan", "_wall_head", "_wall_skull"]) || is(&["wall_torch", "ladder", "vine", "tripwire_hook", "glow_lichen", "sculk_vein", "cocoa"]) {
            Shape::OnWall
        } else if end(&["_wall"]) {
            Shape::Wall
        } else if end(&["_pane"]) || is(&["iron_bars"]) {
            Shape::Pane
        } else if end(&["_trapdoor"]) {
            Shape::Trapdoor
        } else if end(&["_door"]) {
            Shape::Door
        } else if end(&["_carpet"]) || is(&["lily_pad", "leaf_litter", "pink_petals"]) {
            Shape::Carpet
        } else if is(&["snow"]) {
            if self.prop("layers") == "8" { Shape::Full } else { Shape::Snow }
        } else if end(&["torch", "_candle"]) || is(&["candle", "end_rod", "lightning_rod", "flower_pot", "sea_pickle"]) || n.starts_with("potted_") {
            Shape::Torch
        } else if end(&["lantern"]) && !is(&["sea_lantern", "jack_o_lantern"]) {
            Shape::Lantern
        } else if is(&["chain", "iron_chain"]) || end(&["_chain"]) {
            Shape::Chain
        } else if end(&["_pressure_plate", "_rail"]) || is(&["rail", "redstone_wire", "tripwire", "repeater", "comparator"]) {
            Shape::Plate
        } else if end(&["_button", "_bud", "_cluster", "_head", "_skull"]) || is(&["lever", "bell", "brewing_stand", "pointed_dripstone", "scaffolding"]) {
            Shape::Small
        } else if is(&["chest", "trapped_chest", "ender_chest", "decorated_pot"]) {
            Shape::Chest
        } else if end(&["_bed"]) {
            Shape::Bed
        } else if end(&["_sapling", "_tulip", "_mushroom", "_roots", "_orchid", "_fungus", "_vines", "_vines_plant", "_sprouts", "_sign", "_banner", "_coral", "_coral_fan", "grass", "fern", "_bush", "_stem", "_flower", "_propagule", "_bluet", "_daisy"])
            && !is(&["grass_block"])
            || is(&["dandelion", "poppy", "allium", "cornflower", "lily_of_the_valley", "wither_rose", "torchflower", "sunflower", "lilac", "rose_bush", "peony", "sugar_cane", "bamboo", "cobweb", "wheat", "carrots", "potatoes", "beetroots", "nether_wart", "kelp", "kelp_plant", "seagrass", "tall_seagrass", "fire", "soul_fire", "dead_bush", "hanging_roots", "spore_blossom", "big_dripleaf", "small_dripleaf"])
        {
            Shape::Plant
        } else {
            Shape::Full
        }
    }

    pub fn translucent(&self) -> bool {
        let n = &self.name;
        self.shape() != Shape::Air && (n.contains("glass") || matches!(n.as_str(), "water" | "ice" | "slime_block" | "honey_block" | "bubble_column"))
    }

    /// Full cube one can stand on and attach things to.
    pub fn solid(&self) -> bool {
        self.shape() == Shape::Full
    }

    pub fn light(&self) -> u8 {
        let n = self.name.as_str();
        let lit = self.prop("lit") == "true";
        match n {
            "lava" | "glowstone" | "sea_lantern" | "shroomlight" | "jack_o_lantern" | "lantern" | "beacon" | "fire" | "ochre_froglight" | "verdant_froglight" | "pearlescent_froglight" | "end_gateway" | "conduit" | "lava_cauldron" => 15,
            "torch" | "wall_torch" | "end_rod" => 14,
            "campfire" if self.prop("lit") != "false" => 15,
            "soul_torch" | "soul_wall_torch" | "soul_lantern" | "soul_fire" | "crying_obsidian" => 10,
            "soul_campfire" if self.prop("lit") != "false" => 10,
            "furnace" | "blast_furnace" | "smoker" if lit => 13,
            "redstone_lamp" if lit => 15,
            "redstone_torch" => 7,
            "light" => self.prop("level").parse().unwrap_or(15),
            "glow_lichen" => 7,
            "amethyst_cluster" => 5,
            "magma_block" => 3,
            "copper_bulb" if lit => 15,
            _ if n.ends_with("candle") && lit => 3 * self.prop("candles").parse::<u8>().unwrap_or(1).min(5),
            // mod blocks: the usual names for lamps
            _ if self.ns != "minecraft" && ["lamp", "lantern", "laterne", "leucht", "torch", "fackel", "licht", "glow"].iter().any(|k| n.contains(k)) => 14,
            _ => 0,
        }
    }

    /// Falls down when nothing is below.
    pub fn falls(&self) -> bool {
        let n = self.name.as_str();
        matches!(n, "sand" | "red_sand" | "gravel" | "dragon_egg" | "suspicious_sand" | "suspicious_gravel") || n.ends_with("concrete_powder") || n.ends_with("anvil")
    }

    /// Boxes in 1/16 block. `conn` = neighbours a fence, wall or pane reaches to: n, e, s, w.
    pub fn boxes(&self, conn: [bool; 4]) -> Vec<[f32; 6]> {
        let facing = self.prop("facing");
        // draw a box given for facing=north at the block's real facing
        let turn = |b: [f32; 6]| -> [f32; 6] {
            let [x0, y0, z0, x1, y1, z1] = b;
            match facing {
                "south" => [16.0 - x1, y0, 16.0 - z1, 16.0 - x0, y1, 16.0 - z0],
                "east" => [16.0 - z1, y0, x0, 16.0 - z0, y1, x1],
                "west" => [z0, y0, 16.0 - x1, z1, y1, 16.0 - x0],
                _ => b,
            }
        };
        let arms = |b: &mut Vec<[f32; 6]>, a: f32, y0: f32, y1: f32| {
            let c = 16.0 - a;
            for (on, r) in conn.iter().zip([[a, y0, 0.0, c, y1, a], [c, y0, a, 16.0, y1, c], [a, y0, c, c, y1, 16.0], [0.0, y0, a, a, y1, c]]) {
                if *on {
                    b.push(r);
                }
            }
        };
        let top = self.prop("half") == "top" || self.prop("type") == "top";
        match self.shape() {
            Shape::Air => vec![],
            Shape::Full => vec![[0.0, 0.0, 0.0, 16.0, 16.0, 16.0]],
            Shape::Fluid => vec![[0.0, 0.0, 0.0, 16.0, 14.2, 16.0]],
            Shape::Slab => vec![if top { [0.0, 8.0, 0.0, 16.0, 16.0, 16.0] } else { [0.0, 0.0, 0.0, 16.0, 8.0, 16.0] }],
            Shape::Stairs => {
                let (a, b, c, d) = if top { (8.0, 16.0, 0.0, 8.0) } else { (0.0, 8.0, 8.0, 16.0) };
                let mut v = vec![[0.0, a, 0.0, 16.0, b, 16.0]];
                match self.prop("shape") {
                    "outer_left" => v.push(turn([0.0, c, 0.0, 8.0, d, 8.0])),
                    "outer_right" => v.push(turn([8.0, c, 0.0, 16.0, d, 8.0])),
                    s => {
                        v.push(turn([0.0, c, 0.0, 16.0, d, 8.0]));
                        match s {
                            "inner_left" => v.push(turn([0.0, c, 8.0, 8.0, d, 16.0])),
                            "inner_right" => v.push(turn([8.0, c, 8.0, 16.0, d, 16.0])),
                            _ => {}
                        }
                    }
                }
                v
            }
            Shape::Fence => {
                let mut v = vec![[6.0, 0.0, 6.0, 10.0, 16.0, 10.0]];
                arms(&mut v, 7.0, 12.0, 15.0);
                arms(&mut v, 7.0, 6.0, 9.0);
                v
            }
            Shape::Gate => vec![turn([0.0, 5.0, 7.0, 16.0, 16.0, 9.0])],
            Shape::Wall => {
                let straight = conn == [true, false, true, false] || conn == [false, true, false, true];
                let mut v = if straight && self.prop("up") != "true" { vec![[5.0, 0.0, 5.0, 11.0, 14.0, 11.0]] } else { vec![[4.0, 0.0, 4.0, 12.0, 16.0, 12.0]] };
                arms(&mut v, 5.0, 0.0, 14.0);
                v
            }
            Shape::Pane => {
                let mut v = vec![[7.0, 0.0, 7.0, 9.0, 16.0, 9.0]];
                arms(&mut v, 7.0, 0.0, 16.0);
                v
            }
            // a door stands on the side it faces away from
            Shape::Door => {
                let open = self.prop("open") == "true";
                let b = turn([0.0, 0.0, 13.0, 16.0, 16.0, 16.0]);
                if !open {
                    vec![b]
                } else if matches!(facing, "north" | "south") == (self.prop("hinge") != "right") {
                    vec![[13.0, 0.0, 0.0, 16.0, 16.0, 16.0]]
                } else {
                    vec![[0.0, 0.0, 0.0, 3.0, 16.0, 16.0]]
                }
            }
            Shape::Trapdoor => vec![if self.prop("open") == "true" {
                turn([0.0, 0.0, 13.0, 16.0, 16.0, 16.0])
            } else if top {
                [0.0, 13.0, 0.0, 16.0, 16.0, 16.0]
            } else {
                [0.0, 0.0, 0.0, 16.0, 3.0, 16.0]
            }],
            Shape::Carpet => vec![[0.0, 0.0, 0.0, 16.0, 1.0, 16.0]],
            Shape::Snow => vec![[0.0, 0.0, 0.0, 16.0, 2.0 * self.prop("layers").parse::<f32>().unwrap_or(1.0), 16.0]],
            Shape::OnWall => {
                if self.name.contains("torch") {
                    return vec![turn([7.0, 3.0, 11.0, 9.0, 13.0, 16.0])];
                }
                if facing.is_empty() {
                    let sides = [("north", [0.0, 0.0, 0.0, 16.0, 16.0, 1.0]), ("east", [15.0, 0.0, 0.0, 16.0, 16.0, 16.0]), ("south", [0.0, 0.0, 15.0, 16.0, 16.0, 16.0]), ("west", [0.0, 0.0, 0.0, 1.0, 16.0, 16.0])];
                    return sides.iter().filter(|(k, _)| self.prop(k) == "true").map(|(_, b)| *b).collect();
                }
                let (a, b) = if self.name.contains("sign") { (4.0, 12.0) } else { (0.0, 16.0) };
                vec![turn([0.0, a, 14.0, 16.0, b, 16.0])]
            }
            Shape::Torch => vec![[7.0, 0.0, 7.0, 9.0, 10.0, 9.0]],
            Shape::Lantern => {
                if self.prop("hanging") == "true" {
                    vec![[5.0, 1.0, 5.0, 11.0, 8.0, 11.0], [7.0, 8.0, 7.0, 9.0, 16.0, 9.0]]
                } else {
                    vec![[5.0, 0.0, 5.0, 11.0, 7.0, 11.0], [6.0, 7.0, 6.0, 10.0, 9.0, 10.0]]
                }
            }
            Shape::Chain => vec![match self.prop("axis") {
                "x" => [0.0, 6.5, 6.5, 16.0, 9.5, 9.5],
                "z" => [6.5, 6.5, 0.0, 9.5, 9.5, 16.0],
                _ => [6.5, 0.0, 6.5, 9.5, 16.0, 9.5],
            }],
            Shape::Plate => vec![[1.0, 0.0, 1.0, 15.0, 1.0, 15.0]],
            Shape::Small => vec![[4.0, 0.0, 4.0, 12.0, 9.0, 12.0]],
            Shape::Plant => vec![[2.0, 0.0, 7.5, 14.0, 12.0, 8.5], [7.5, 0.0, 2.0, 8.5, 12.0, 14.0]],
            Shape::Chest => vec![[1.0, 0.0, 1.0, 15.0, 14.0, 15.0]],
            Shape::Bed => vec![[0.0, 3.0, 0.0, 16.0, 9.0, 16.0]],
        }
    }

    /// Turns facing, axis, rotation and side properties clockwise (seen from above) by quarter turns.
    pub fn rotate(&mut self, quarters: i32) {
        const D: [&str; 4] = ["north", "east", "south", "west"];
        let q = quarters.rem_euclid(4) as usize;
        let old = self.props.clone();
        for (k, v) in &old {
            if let Some(i) = D.iter().position(|d| d == k) {
                self.props.insert(D[(i + q) % 4].into(), v.clone());
            }
        }
        if let Some(i) = D.iter().position(|d| *d == self.prop("facing")) {
            self.props.insert("facing".into(), D[(i + q) % 4].into());
        }
        if q % 2 == 1 {
            let a = match self.prop("axis") {
                "x" => "z",
                "z" => "x",
                _ => "",
            };
            if !a.is_empty() {
                self.props.insert("axis".into(), a.into());
            }
        }
        if let Ok(r) = self.prop("rotation").parse::<usize>() {
            self.props.insert("rotation".into(), ((r + 4 * q) % 16).to_string());
        }
    }

    /// Mirrored left-right along `x` (east-west swapped) or `z` (north-south swapped).
    pub fn mirror(&mut self, x: bool) {
        let swap = |d: &str| -> String {
            match (d, x) {
                ("east", true) => "west",
                ("west", true) => "east",
                ("north", false) => "south",
                ("south", false) => "north",
                (o, _) => o,
            }
            .into()
        };
        let old = self.props.clone();
        for (k, v) in &old {
            let nk = swap(k);
            if nk != *k {
                self.props.insert(nk, v.clone());
            }
        }
        if let Some(f) = old.get("facing") {
            self.props.insert("facing".into(), swap(f));
        }
        if let Ok(r) = self.prop("rotation").parse::<i32>() {
            self.props.insert("rotation".into(), (if x { 16 - r } else { 8 - r }).rem_euclid(16).to_string());
        }
        for (k, a, b) in [("hinge", "left", "right"), ("shape", "_left", "_right"), ("type", "left", "right")] {
            let v = self.prop(k).to_string();
            if v.ends_with(a) {
                self.props.insert(k.into(), v.replace(a, b));
            } else if v.ends_with(b) {
                self.props.insert(k.into(), v.replace(b, a));
            }
        }
    }
}

/// Colours of one block, with real textures when the resource folder of the mod (or an unpacked
/// vanilla one) is given.
#[derive(Clone)]
pub struct Skin {
    pub rgb: [Rgb; 3],
    pub tex: [Option<std::sync::Arc<Texture>>; 3],
    /// false = neither in the vanilla table nor in the given folders
    pub found: bool,
}

pub fn skin(s: &State, assets: &[PathBuf]) -> Skin {
    // derived blocks look like their material: x_stairs -> x_planks / x / x_block / xs
    let base = ["_stairs", "_slab", "_wall", "_fence_gate", "_fence", "_trapdoor", "_door", "_button", "_pressure_plate", "_carpet", "_pane"]
        .iter()
        .find_map(|e| s.name.strip_suffix(e))
        .unwrap_or(&s.name);
    let mut tex = [None, None, None];
    for dir in assets {
        let load = |n: &str| -> Option<std::sync::Arc<Texture>> {
            let f = |d: &Path| d.join(&s.ns).join("textures").join("block").join(format!("{n}.png"));
            [f(&dir.join("assets")), f(dir)].iter().find(|p| p.is_file()).and_then(|p| Texture::load_png(p).ok()).map(std::sync::Arc::new)
        };
        let any = |ends: &[&str]| [s.name.as_str(), base].iter().find_map(|n| ends.iter().find_map(|e| load(&format!("{n}{e}"))));
        let side = any(&["_side", "", "_0", "_planks", "s", "_front", "_bottom"]);
        let top = any(&["_top", "_end"]).or_else(|| side.clone());
        if side.is_some() || top.is_some() {
            tex = [top.clone(), side, any(&["_bottom"]).or(top)];
            break;
        }
    }
    if tex[0].is_some() || tex[1].is_some() {
        let avg = |t: &Option<std::sync::Arc<Texture>>| t.as_ref().or(tex[0].as_ref()).map_or([128; 3], |t| average(t));
        return Skin { rgb: [avg(&tex[0]), avg(&tex[1]), avg(&tex[2])], tex, found: true };
    }
    let vanilla = [s.name.clone(), format!("{base}_planks"), base.to_string(), format!("{base}s"), format!("{base}_block")];
    match vanilla.iter().find_map(|n| table().get(n.as_str())) {
        Some(c) => {
            let mut c = *c;
            if s.prop("axis") == "x" || s.prop("axis") == "z" {
                c = [c[1]; 3]; // a lying log shows its bark from above
            }
            Skin { rgb: c, tex, found: s.ns == "minecraft" }
        }
        None => {
            // unknown mod block: a quiet grey-brown that still differs per name
            let h = crate::noise::hash(&s.name.bytes().map(|b| b as i64).collect::<Vec<_>>());
            let v = 95.0 + 80.0 * h;
            Skin { rgb: [[v as u8, (v * 0.96) as u8, (v * 0.9) as u8]; 3], tex, found: false }
        }
    }
}

fn average(t: &Texture) -> Rgb {
    let (mut s, mut n) = ([0u64; 3], 0u64);
    for y in 0..t.h.min(t.w) as i64 {
        for x in 0..t.w as i64 {
            let c = t.get(x, y);
            if c[3] > 20 {
                (0..3).for_each(|k| s[k] += c[k] as u64);
                n += 1;
            }
        }
    }
    s.map(|v| (v / n.max(1)) as u8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_turn_and_mirror() {
        let mut s = State::parse("oak_stairs[facing=north,shape=inner_left]");
        s.rotate(1);
        assert_eq!(s.text(), "minecraft:oak_stairs[facing=east,shape=inner_left]");
        s.mirror(true);
        assert_eq!(s.text(), "minecraft:oak_stairs[facing=west,shape=inner_right]");
        let mut s = State::parse("minecraft:vine[north=true,south=false,east=false,west=false]");
        s.rotate(3);
        assert_eq!(s.prop("west"), "true");
        assert_eq!(s.prop("north"), "false");
        let mut l = State::parse("oak_log[axis=x]");
        l.rotate(1);
        assert_eq!(l.prop("axis"), "z");
    }

    #[test]
    fn every_vanilla_block_has_colour_and_shape() {
        assert!(table().len() > 1000);
        for n in names() {
            let s = State::parse(n);
            assert!(skin(&s, &[]).found, "{n}");
            for b in s.boxes([true; 4]) {
                assert!((0..3).all(|k| b[k] < b[k + 3] && b[k] >= 0.0 && b[k + 3] <= 16.0), "{n} {b:?}");
            }
        }
        assert_eq!(nearest([125, 125, 125], &[]).contains("stone") || nearest([125, 125, 125], &[]).contains("andesite"), true);
        assert!(nearest([160, 40, 35], &[]).contains("red"));
    }
}
