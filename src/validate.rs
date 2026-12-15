//! `check`: finds modelling mistakes before they show up in game.

use std::fmt;

use crate::model::{Model, Uv};
use crate::uv::Rect;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Warn,
    Error,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Diag {
    pub level: Level,
    pub line: Option<usize>,
    pub code: &'static str,
    pub msg: String,
}

impl fmt::Display for Diag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let lvl = match self.level {
            Level::Error => "FEHLER",
            Level::Warn => "WARNUNG",
        };
        match self.line {
            Some(l) => write!(f, "{lvl} [{}] Zeile {l}: {}", self.code, self.msg),
            None => write!(f, "{lvl} [{}] {}", self.code, self.msg),
        }
    }
}

/// Bone names GeckoLib treats specially (formats.md §4.3).
const SPECIAL: &[&str] = &[
    "head",
    "armorHead",
    "armorBody",
    "armorRightArm",
    "armorLeftArm",
    "armorRightLeg",
    "armorLeftLeg",
    "armorRightBoot",
    "armorLeftBoot",
];

/// Tolerance in pixels for "pivot sits at the joint".
const JOINT_TOL: f64 = 1.0;

pub fn check(m: &Model) -> Vec<Diag> {
    let mut d = Vec::new();
    let mut push = |level, line, code, msg: String| d.push(Diag { level, line, code, msg });

    if m.has_mesh {
        push(Level::Error, None, "mesh", "Modell enthält Meshes (poly_mesh). GeckoLib 4 und 5 zeichnen keine Meshes – nur Würfel verwenden.".into());
    }

    // 1. names, parents, cycles
    for (i, b) in m.bones.iter().enumerate() {
        if m.bones[..i].iter().any(|o| o.name == b.name) {
            push(Level::Error, b.line, "bone-name", format!("Bone-Name «{}» kommt mehrfach vor", b.name));
        }
        if let Some(p) = &b.parent {
            if p == &b.name {
                push(Level::Error, b.line, "parent", format!("Bone «{}» ist sein eigener Parent", b.name));
            } else if m.bone(p).is_none() {
                push(Level::Error, b.line, "parent", format!("Parent «{p}» von Bone «{}» gibt es nicht", b.name));
            } else if m.ancestors(&b.name).len() >= m.bones.len() || cyclic(m, &b.name) {
                push(Level::Error, b.line, "parent", format!("Bone «{}» liegt in einem Parent-Zyklus", b.name));
            }
        }
        for (j, c) in b.cubes.iter().enumerate() {
            if b.cubes[..j].iter().any(|o| o.name == c.name) {
                push(Level::Error, c.line, "cube-name", format!("Würfel «{}» kommt in Bone «{}» mehrfach vor", c.name, b.name));
            }
        }
    }

    // 2. special bone names with wrong spelling
    for b in &m.bones {
        if let Some(s) = SPECIAL.iter().find(|s| s.eq_ignore_ascii_case(&b.name) && **s != b.name) {
            push(Level::Warn, b.line, "special-name", format!("Bone «{}» heisst bei GeckoLib «{s}» (Gross-/Kleinschreibung zählt)", b.name));
        }
    }

    // 2b. "right"/"left" in the name but on the wrong side. The entity looks to -z,
    //     so its right side is +x in editor space (Bedrock geometry.humanoid: rightArm at file x = -5).
    for b in &m.bones {
        if b.cubes.is_empty() {
            continue;
        }
        let lower = b.name.to_ascii_lowercase();
        let (min_x, max_x) = b.cubes.iter().fold((f64::MAX, f64::MIN), |(lo, hi), c| {
            (lo.min(c.from[0]), hi.max(c.to()[0]))
        });
        let center = (min_x + max_x) / 2.0;
        let wrong = if lower.contains("right") && !lower.contains("left") {
            center < 0.0
        } else if lower.contains("left") && !lower.contains("right") {
            center > 0.0
        } else {
            false
        };
        if wrong {
            push(
                Level::Warn,
                b.line,
                "side-name",
                format!(
                    "Bone «{}» liegt auf der falschen Seite. Der Mob schaut nach -z, rechts ist +x, links ist -x.",
                    b.name
                ),
            );
        }
    }

    // 3. cube sizes
    for b in &m.bones {
        for c in &b.cubes {
            if c.size.iter().any(|v| *v < 0.0) {
                push(Level::Error, c.line, "size", format!("{}.{}: negative Grösse", b.name, c.name));
            }
            if c.size.iter().filter(|v| **v == 0.0).count() >= 2 {
                push(Level::Error, c.line, "size", format!("{}.{}: mindestens zwei Achsen sind 0 – der Würfel ist unsichtbar", b.name, c.name));
            }
        }
    }

    // 4. joints: pivot at the joint, cubes in the right bone
    for b in &m.bones {
        if b.cubes.is_empty() {
            if m.children(&b.name).is_empty() {
                push(Level::Warn, b.line, "empty-bone", format!("Bone «{}» hat weder Würfel noch Kinder", b.name));
            }
            continue;
        }
        let descendants = descendants(m, &b.name);
        // the joint may sit on the bone's own cubes or on those of its children (e.g. head pivot inside the jaw)
        let near_joint = b.cubes.iter().any(|c| c.contains(b.pivot, JOINT_TOL))
            || descendants
                .iter()
                .filter_map(|n| m.bone(n))
                .flat_map(|o| &o.cubes)
                .any(|c| c.contains(b.pivot, JOINT_TOL));
        if !near_joint {
            push(
                Level::Warn,
                b.line,
                "pivot",
                format!(
                    "Pivot von Bone «{}» {:?} liegt bei keinem seiner Würfel. Beim Drehen schwingt der Bone um einen Punkt neben sich.",
                    b.name, b.pivot
                ),
            );
        }
        let ancestors = m.ancestors(&b.name);
        for c in &b.cubes {
            if c.contains(b.pivot, 0.0) {
                continue;
            }
            // A cube that holds the joint of an ancestor (with its own cubes) but not its own joint
            // most likely belongs to that ancestor – e.g. the torso put into the arm bone.
            // Joints of children or siblings inside a cube are normal anatomy (sockets), so they don't count.
            let owner = ancestors
                .iter()
                .filter_map(|a| m.bone(a))
                .filter(|o| !o.cubes.is_empty())
                .find(|o| c.contains(o.pivot, 0.0));
            if let Some(o) = owner {
                push(
                    Level::Warn,
                    c.line,
                    "wrong-bone",
                    format!(
                        "Würfel «{}.{}» enthält das Gelenk von Bone «{}», aber nicht das von «{}». \
                         Gehört er zu «{}»? Sonst bewegt er sich mit, wenn «{}» animiert wird.",
                        b.name, c.name, o.name, b.name, o.name, b.name
                    ),
                );
            }
        }
    }

    // 5. UV inside texture, no overlaps (identical rects of identical cubes = shared on purpose)
    let mut rects: Vec<(String, Rect, [f64; 3], Option<usize>)> = Vec::new();
    for b in &m.bones {
        for c in &b.cubes {
            match c.uv {
                Uv::Box([u, v]) => {
                    let (w, h) = c.box_uv_footprint();
                    if u < 0.0 || v < 0.0 || u + w as f64 > m.tex_w as f64 || v + h as f64 > m.tex_h as f64 {
                        push(
                            Level::Error,
                            c.line,
                            "uv-bounds",
                            format!("{}.{}: Box-UV ({u},{v}) {w}x{h} ragt über die Textur {}x{}", b.name, c.name, m.tex_w, m.tex_h),
                        );
                    }
                    rects.push((
                        format!("{}.{}", b.name, c.name),
                        Rect { x: u.max(0.0) as u32, y: v.max(0.0) as u32, w, h },
                        c.size,
                        c.line,
                    ));
                }
                Uv::Auto | Uv::SharedWith(..) => {
                    push(Level::Error, c.line, "uv-missing", format!("{}.{}: keine UV zugewiesen", b.name, c.name));
                }
                Uv::PerFace(ref faces) => {
                    for f in faces {
                        let (x0, x1) = (f.uv[0].min(f.uv[0] + f.size[0]), f.uv[0].max(f.uv[0] + f.size[0]));
                        let (y0, y1) = (f.uv[1].min(f.uv[1] + f.size[1]), f.uv[1].max(f.uv[1] + f.size[1]));
                        if x0 < 0.0 || y0 < 0.0 || x1 > m.tex_w as f64 + 1e-6 || y1 > m.tex_h as f64 + 1e-6 {
                            push(
                                Level::Warn,
                                c.line,
                                "uv-bounds",
                                format!("{}.{}: Fläche {} ragt über die Textur {}x{}", b.name, c.name, f.name, m.tex_w, m.tex_h),
                            );
                        }
                    }
                }
            }
        }
    }
    for (i, (na, ra, sa, la)) in rects.iter().enumerate() {
        for (nb, rb, sb, _) in &rects[i + 1..] {
            let shared = ra == rb && sa.map(f64::floor) == sb.map(f64::floor);
            if ra.overlaps(rb) && !shared {
                push(Level::Error, *la, "uv-overlap", format!("Box-UV von {na} und {nb} überlappen sich"));
            }
        }
    }

    // 6. animations
    for a in &m.animations {
        if a.tracks.is_empty() && a.sounds.is_empty() && a.events.is_empty() {
            push(Level::Warn, a.line, "anim-empty", format!("Animation «{}» bewegt nichts", a.name));
        }
        for tr in &a.tracks {
            let line = tr.keys.first().and_then(|k| k.line);
            if m.bone(&tr.bone).is_none() {
                push(
                    Level::Error,
                    line,
                    "anim-bone",
                    format!("Animation «{}»: Bone «{}» gibt es im Modell nicht", a.name, tr.bone),
                );
            }
            if tr.channel == crate::model::Channel::Scale
                && tr.keys.iter().any(|k| k.value.iter().any(|v| *v == 0.0))
            {
                push(
                    Level::Warn,
                    line,
                    "anim-scale",
                    format!("Animation «{}»: scale 0 bei «{}» lässt den Bone verschwinden", a.name, tr.bone),
                );
            }
        }
    }

    d.extend(crate::collide::check(m));
    d.sort_by_key(|x| std::cmp::Reverse(x.level));
    d
}

fn descendants(m: &Model, name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut stack = vec![name.to_string()];
    while let Some(n) = stack.pop() {
        for c in m.children(&n) {
            if c.name != name && !out.contains(&c.name) {
                out.push(c.name.clone());
                stack.push(c.name.clone());
            }
        }
    }
    out
}

fn cyclic(m: &Model, name: &str) -> bool {
    let mut seen = vec![name.to_string()];
    let mut cur = m.bone(name).and_then(|b| b.parent.clone());
    while let Some(p) = cur {
        if seen.contains(&p) {
            return true;
        }
        seen.push(p.clone());
        cur = m.bone(&p).and_then(|b| b.parent.clone());
    }
    false
}

pub fn has_errors(d: &[Diag]) -> bool {
    d.iter().any(|x| x.level == Level::Error)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{layout::build, parse::parse, uv::assign};

    fn diags(src: &str) -> Vec<Diag> {
        let mut m = build(&parse(src).unwrap()).unwrap();
        assign(&mut m).unwrap();
        check(&m)
    }

    fn codes(src: &str) -> Vec<&'static str> {
        diags(src).iter().map(|d| d.code).collect()
    }

    const GOOD: &str = "model g\ntexture 64x64\n\
        bone body pivot 0 12 0\n cube torso size 8 12 4 at 0 12 0\n\
        bone head parent body pivot 0 24 0\n cube skull size 8 8 8 above body.torso\n\
        bone right_arm parent body pivot 6 22 0\n cube arm size 4 12 4 on body.torso +x align top\n\
        mirror right_arm -> left_arm\n\
        bone right_leg parent body pivot 2 12 0\n cube leg size 4 12 4 below body.torso align +x\n\
        mirror right_leg -> left_leg\n";

    #[test]
    fn good_model_is_clean() {
        let d = diags(GOOD);
        assert!(d.is_empty(), "{d:#?}");
    }

    #[test]
    fn torso_in_arm_bone_is_found() {
        // the handbook test: the torso hangs on the arm bone, so raising the arm drags the body along
        let src = "texture 64x64\n\
            bone body pivot 0 12 0\n cube belt size 8 1 4 at 0 12 0\n\
            bone right_arm parent body pivot 6 22 0\n cube arm size 4 12 4 from 4 12 -2\n cube torso size 8 12 4 at 0 12 0\n";
        let d = diags(src);
        let w = d.iter().find(|d| d.code == "wrong-bone").expect("wrong-bone missing");
        assert!(w.msg.contains("right_arm.torso") && w.msg.contains("«body»"), "{}", w.msg);
        assert_eq!(w.line, Some(6));
    }

    #[test]
    fn pivot_far_from_cubes() {
        assert!(codes("bone b pivot 0 50 0\ncube c size 2 2 2 at 0 0 0").contains(&"pivot"));
    }

    #[test]
    fn uv_problems() {
        assert!(codes("texture 32x32\nbone b\ncube c size 2 2 2 at 0 0 0 uv 30 0").contains(&"uv-bounds"));
        assert!(codes("texture 32x32\nbone b\ncube c size 2 2 2 at 0 0 0 uv 0 0\ncube d size 3 3 3 at 0 3 0 uv 2 0").contains(&"uv-overlap"));
    }

    #[test]
    fn special_name_case() {
        assert!(codes("bone Head\ncube c size 2 2 2 at 0 0 0").contains(&"special-name"));
    }

    #[test]
    fn flat_plane_ok_but_line_not() {
        assert!(!codes("bone b\ncube c size 4 0 4 at 0 0 0").contains(&"size"));
        assert!(codes("bone b\ncube c size 4 0 0 at 0 0 0").contains(&"size"));
    }

    #[test]
    fn right_arm_on_left_side_warns() {
        let src = "bone right_arm pivot -6 22 0\ncube arm size 4 12 4 from -8 12 -2";
        assert!(codes(src).contains(&"side-name"));
        assert!(!codes("bone right_arm pivot 6 22 0\ncube arm size 4 12 4 from 4 12 -2").contains(&"side-name"));
    }

    #[test]
    fn empty_bone_warns() {
        assert!(codes("bone lonely").contains(&"empty-bone"));
    }
}
