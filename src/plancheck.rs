//! Checks a building plan for what looks wrong in the game: parts in mid-air, lamps without
//! support, half doors, rooms without an entrance, dark floors, bare walls, unknown blocks.

use crate::blocks::{self, Shape, State};
use crate::plan::{Plan, AIR, VOID};
use crate::validate::{Diag, Level};

fn warn(code: &'static str, msg: String) -> Diag {
    Diag { level: Level::Warn, code, line: None, msg }
}

/// Up to four positions as text.
fn list(p: &Plan, v: &[usize]) -> String {
    let t: Vec<String> = v.iter().take(4).map(|i| {
        let q = pos(p, *i);
        format!("{} {} {}", q[0], q[1] - p.ground as i64, q[2])
    }).collect();
    format!("{}{}", t.join(" | "), if v.len() > 4 { " | …" } else { "" })
}

fn pos(p: &Plan, i: usize) -> [i64; 3] {
    let [w, _, d] = p.size;
    [(i % w) as i64, (i / w / d) as i64, (i / w % d) as i64]
}

const D6: [[i64; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

/// Connected groups of the cells `ok` accepts.
fn groups(p: &Plan, corners: bool, ok: impl Fn(usize) -> bool) -> Vec<Vec<usize>> {
    let mut seen = vec![false; p.cells.len()];
    let mut out = Vec::new();
    let mut near: Vec<[i64; 3]> = D6.to_vec();
    if corners {
        // blocks that touch along an edge still read as one piece
        for a in -1..=1i64 {
            for b in -1..=1i64 {
                for c in -1..=1i64 {
                    if a.abs() + b.abs() + c.abs() == 2 {
                        near.push([a, b, c]);
                    }
                }
            }
        }
    }
    for s in 0..p.cells.len() {
        if seen[s] || !ok(s) {
            continue;
        }
        let mut g = vec![s];
        seen[s] = true;
        let mut k = 0;
        while k < g.len() {
            let q = pos(p, g[k]);
            k += 1;
            for d in &near {
                let n = [q[0] + d[0], q[1] + d[1], q[2] + d[2]];
                if p.inside(n) {
                    let j = p.at(n[0] as usize, n[1] as usize, n[2] as usize);
                    if !seen[j] && ok(j) {
                        seen[j] = true;
                        g.push(j);
                    }
                }
            }
        }
        out.push(g);
    }
    out
}

#[derive(Default)]
pub struct Opts {
    pub assets: Vec<std::path::PathBuf>,
    /// also report dark floors where monsters appear
    pub light: bool,
}

pub fn check(p: &Plan, o: &Opts) -> Vec<Diag> {
    let states = p.states();
    let mut out = Vec::new();
    let st = |i: usize| -> Option<&State> { (!Plan::empty(p.cells[i])).then(|| &states[p.cells[i] as usize]) };
    let at = |q: [i64; 3]| -> Option<&State> {
        let c = p.raw(q);
        (!Plan::empty(c)).then(|| &states[c as usize])
    };
    let full = |q: [i64; 3]| at(q).is_some_and(|s| s.solid());
    if p.count() == 0 {
        return vec![Diag { level: Level::Error, code: "bau-leer", line: None, msg: "der Plan enthält keinen Block".into() }];
    }

    // block names
    let used: std::collections::BTreeSet<u16> = p.cells.iter().copied().filter(|c| !Plan::empty(*c)).collect();
    let mut strange = Vec::new();
    for c in &used {
        let s = &states[*c as usize];
        if s.ns == "minecraft" && !blocks::known(&s.name) {
            out.push(Diag { level: Level::Error, code: "bau-block", line: None, msg: format!("Block {} gibt es in Minecraft nicht.{}", s.name, crate::did_you_mean(&s.name, blocks::names())) });
        } else if !blocks::skin(s, &o.assets).found {
            strange.push(s.name.clone());
        }
    }
    strange.sort();
    strange.dedup();
    if !strange.is_empty() && !o.assets.is_empty() {
        out.push(warn("bau-textur", format!("keine Textur gefunden für {} Mod-Blöcke: {}", strange.len(), strange[..strange.len().min(6)].join(", "))));
    }

    // pieces that hang in the air
    let mut parts = groups(p, true, |i| st(i).is_some_and(|s| !matches!(s.shape(), Shape::Air | Shape::Fluid | Shape::Plant)));
    parts.sort_by_key(|g| std::cmp::Reverse(g.len()));
    let mut air: Vec<&Vec<usize>> = parts.iter().filter(|g| {
        // standing on the lowest layer or on ground the world provides
        let foot = g.iter().any(|i| {
            let q = pos(p, *i);
            q[1] == 0 || (q[1] <= p.ground as i64 && p.raw([q[0], q[1] - 1, q[2]]) == VOID)
        });
        !foot
    }).collect();
    if air.len() == parts.len() {
        air.retain(|g| g.len() != parts[0].len()); // everything floats: a sky island, meant that way
    }
    if !air.is_empty() {
        let n: usize = air.iter().map(|g| g.len()).sum();
        let first: Vec<usize> = air.iter().map(|g| g[0]).collect();
        out.push(warn("bau-schwebt", format!("{} Teile ({n} Blöcke) schweben ohne Verbindung: {}", air.len(), list(p, &first))));
    }

    // single blocks that need something to hold on to
    let (mut loose, mut falls, mut doors, mut leaves) = (vec![], vec![], vec![], 0);
    for i in 0..p.cells.len() {
        let Some(s) = st(i) else { continue };
        let q = pos(p, i);
        let (up, down) = ([q[0], q[1] + 1, q[2]], [q[0], q[1] - 1, q[2]]);
        let unknown_below = q[1] == 0 || p.raw(down) == VOID;
        let stands = unknown_below || at(down).is_some_and(|b| !matches!(b.shape(), Shape::Air | Shape::Fluid | Shape::Plant | Shape::OnWall | Shape::Torch | Shape::Carpet));
        match s.shape() {
            Shape::Torch | Shape::Carpet | Shape::Plate | Shape::Plant if !stands && !["lightning_rod", "end_rod", "hanging_roots", "spore_blossom"].contains(&s.name.as_str()) && at(down).is_none_or(|b| b.shape() != Shape::Plant && b.name != "water") && !s.name.contains("vine") => loose.push(i),
            Shape::Lantern => {
                let hangs = p.raw(up) == VOID && p.inside(up) || at(up).is_some_and(|b| !matches!(b.shape(), Shape::Air | Shape::Fluid | Shape::Plant));
                if if s.prop("hanging") == "true" { !hangs } else { !stands } {
                    loose.push(i);
                }
            }
            Shape::OnWall if !s.prop("facing").is_empty() => {
                let d = match s.prop("facing") {
                    "north" => [0, 0, 1],
                    "south" => [0, 0, -1],
                    "east" => [-1, 0, 0],
                    _ => [1, 0, 0],
                };
                let b = [q[0] + d[0], q[1], q[2] + d[2]];
                if p.inside(b) && p.raw(b) != VOID && at(b).is_none_or(|b| matches!(b.shape(), Shape::Air | Shape::Fluid | Shape::Plant)) {
                    loose.push(i);
                }
            }
            Shape::Door => {
                let lower = s.prop("half") != "upper";
                let o = at(if lower { up } else { down });
                if !o.is_some_and(|o| o.name == s.name && (o.prop("half") != "upper") != lower) || (lower && !stands) {
                    doors.push(i);
                }
            }
            _ => {}
        }
        if s.falls() && !unknown_below && at(down).is_none_or(|b| matches!(b.shape(), Shape::Fluid | Shape::Torch | Shape::Plant | Shape::Carpet)) {
            falls.push(i);
        }
        if s.name.ends_with("_leaves") && s.prop("persistent") != "true" {
            leaves += 1;
        }
    }
    for (code, v, m) in [
        ("bau-halt", &loose, "Lampen, Teppiche oder Pflanzen haben nichts, woran sie halten"),
        ("bau-faellt", &falls, "Blöcke fallen herunter (Sand, Kies, Amboss), darunter fehlt ein Block"),
        ("bau-tuer", &doors, "Türhälften sind allein oder stehen in der Luft"),
    ] {
        if !v.is_empty() {
            out.push(warn(code, format!("{} {m}: {}", v.len(), list(p, v))));
        }
    }
    if leaves > 0 {
        out.push(warn("bau-laub", format!("{leaves} Blätter ohne persistent=true verschwinden im Spiel, wenn kein Stamm nah ist")));
    }

    // rooms nobody can enter: air pockets without a way out (doors count as open)
    let pass = |i: usize| match st(i) {
        None => p.cells[i] == AIR || p.cells[i] == VOID,
        Some(s) => !matches!(s.shape(), Shape::Full | Shape::Slab | Shape::Stairs | Shape::Fence | Shape::Wall | Shape::Pane | Shape::Fluid) || s.name.contains("_door"),
    };
    let edge = |i: usize| {
        let q = pos(p, i);
        q[0] == 0 || q[2] == 0 || q[0] == p.size[0] as i64 - 1 || q[2] == p.size[2] as i64 - 1 || q[1] == p.size[1] as i64 - 1
    };
    for g in groups(p, false, pass) {
        if g.len() < 12 || g.iter().any(|i| edge(*i) || p.cells[*i] == VOID) {
            continue;
        }
        // only where a player can stand
        let stand = g.iter().filter(|i| { let q = pos(p, **i); full([q[0], q[1] - 1, q[2]]) && p.raw([q[0], q[1] + 1, q[2]]) == AIR }).count();
        if stand >= 4 {
            out.push(warn("bau-raum", format!("geschlossener Raum mit {} Luftblöcken ohne Eingang bei {}", g.len(), list(p, &g[..1]))));
        }
    }

    // bare walls: the largest flat area of one block per side
    for (axis, sign, name) in [(2, -1, "Nord"), (0, 1, "Ost"), (2, 1, "Süd"), (0, -1, "West")] {
        if let Some((w, h, c, q)) = bare(p, &states, axis, sign)
            && w * h >= 90 && w >= 8 && h >= 6
        {
            let n = p.palette[c as usize].split('[').next().unwrap().trim_start_matches("minecraft:");
            out.push(warn("bau-flach", format!("{name}seite: {w}x{h} Blöcke {n} ohne Tiefe ab {} {} {}. Pfeiler, Sims, Fenster oder zweiter Stein gliedern die Wand", q[0], q[1] - p.ground as i64, q[2])));
        }
    }

    if o.light {
        let l = crate::planview::light(p, &states);
        let dark: Vec<usize> = (0..p.cells.len()).filter(|i| {
            let q = pos(p, *i);
            // roofed floor with two blocks of head room and no light at all
            p.cells[*i] == AIR && l[*i] == 0 && full([q[0], q[1] - 1, q[2]]) && p.raw([q[0], q[1] + 1, q[2]]) == AIR && (q[1] + 2..p.size[1] as i64).any(|y| at([q[0], y, q[2]]).is_some_and(|s| s.solid() && !s.name.ends_with("_leaves") && !s.name.ends_with("_log")))
        }).collect();
        if !dark.is_empty() {
            out.push(warn("bau-dunkel", format!("{} Bodenfelder im Innern ohne Licht, dort erscheinen Monster: {}", dark.len(), list(p, &dark))));
        }
    }
    out
}

/// Largest rectangle of equal, exposed full blocks on one side: width, height, block, corner.
fn bare(p: &Plan, states: &[State], axis: usize, sign: i64) -> Option<(usize, usize, u16, [i64; 3])> {
    let u = 2 - axis;
    let (nu, nh, nd) = (p.size[u], p.size[1], p.size[axis]);
    let mut best: Option<(usize, usize, u16, [i64; 3])> = None;
    for a in 0..nd as i64 {
        let mut run = vec![(0usize, VOID); nu];
        for y in 0..nh as i64 {
            for k in 0..nu {
                let mut q = [0, y, 0];
                q[axis] = a;
                q[u] = k as i64;
                let c = p.raw(q);
                q[axis] += sign;
                let out = p.raw(q);
                let open = Plan::empty(out) || !states[out as usize].solid();
                // natural ground is no wall
                let wall = !Plan::empty(c) && states[c as usize].solid() && open && !["stone", "dirt", "grass_block", "sand", "gravel", "leaves", "terracotta", "red_sand", "snow_block"].iter().any(|n| states[c as usize].name == *n || states[c as usize].name.ends_with("_leaves"));
                run[k] = if !wall { (0, VOID) } else if run[k].1 == c { (run[k].0 + 1, c) } else { (1, c) };
            }
            for k in 0..nu {
                let (mut h, c) = run[k];
                let mut j = k;
                while h > 0 && j < nu && run[j].1 == c && run[j].0 > 0 {
                    h = h.min(run[j].0);
                    j += 1;
                    let w = j - k;
                    if best.as_ref().is_none_or(|b| w * h > b.0 * b.1) {
                        let mut q = [0, y - h as i64 + 1, 0];
                        q[axis] = a;
                        q[u] = k as i64;
                        best = Some((w, h, c, q));
                    }
                }
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(s: &str) -> Vec<&'static str> {
        let p = crate::bau::compile(s, std::path::Path::new(".")).unwrap();
        check(&p, &Opts { assets: vec![], light: true }).iter().map(|d| d.code).collect()
    }

    #[test]
    fn finds_typical_building_mistakes() {
        assert!(codes("plan t size 9 9 9\nbox 0 0 0 8 0 8 oak_planks").is_empty());
        assert_eq!(codes("plan t size 9 9 9\nbox 0 0 0 8 0 8 oak_planks\nput 4 5 4 gold_block"), ["bau-schwebt"]);
        assert_eq!(codes("plan t size 9 9 9\nbox 0 0 0 8 0 8 oak_planks\nclear 0 1 0 8 8 8\nput 4 1 4 lantern[hanging=true]"), ["bau-halt"]);
        assert_eq!(codes("plan t size 9 9 9\nbox 0 0 0 8 0 8 oak_planks\nput 4 1 4 oak_door[half=lower]"), ["bau-tuer"]);
        assert_eq!(codes("plan t size 9 9 9\nput 0 0 0 stone\nbox 1 1 1 7 6 7 bricks hollow\nput 1 0 1 stone\nput 4 2 4 lantern[hanging=false]\nput 4 1 4 oak_fence"), ["bau-raum"]);
        assert!(codes("plan t size 20 12 5\nbox 0 0 2 19 9 2 bricks").contains(&"bau-flach"));
    }
}
