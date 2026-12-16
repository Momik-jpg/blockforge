//! Turns parsed statements into a `Model`: resolves relative placement and mirroring.

use crate::model::{Animation, Bone, Channel, Cube, Face, Key, Locator, Model, Track, Uv, Vec3};
use crate::parse::{err, BfError, CubeRef, Line, Place, Stmt};

pub fn build(lines: &[Line]) -> Result<Model, BfError> {
    let mut m = Model {
        name: "model".into(),
        tex_w: 64,
        tex_h: 64,
        bones: Vec::new(),
        has_mesh: false,
        animations: Vec::new(),
        look: Default::default(),
    };
    // source bone -> mirrored bone, so mirrored children can follow mirrored parents
    let mut mirrored: Vec<(String, String)> = Vec::new();

    for l in lines {
        match &l.stmt {
            Stmt::Model(n) => m.name = n.clone(),
            Stmt::Texture(w, h, file) => {
                m.tex_w = *w;
                m.tex_h = *h;
                m.look.file = file.clone();
            }
            Stmt::Mark { bone, cube, face, rect, color, glow } => {
                let Some(b) = m.bone(bone) else {
                    return err(l.no, format!("Bone «{bone}» gibt es (noch) nicht.{}", crate::did_you_mean(bone, m.bones.iter().map(|b| b.name.as_str()))));
                };
                let Some(c) = b.cubes.iter().find(|c| &c.name == cube) else {
                    return err(l.no, format!("Würfel «{cube}» gibt es in Bone «{bone}» nicht.{}", crate::did_you_mean(cube, b.cubes.iter().map(|c| c.name.as_str()))));
                };
                // face size as seen from outside: width along u, height along v
                let (fw, fh) = match face {
                    Face::PosX | Face::NegX => (c.size[2], c.size[1]),
                    Face::PosZ | Face::NegZ => (c.size[0], c.size[1]),
                    Face::PosY | Face::NegY => (c.size[0], c.size[2]),
                };
                if rect[0] < 0.0 || rect[1] < 0.0 || rect[0] + rect[2] > fw + 1e-9 || rect[1] + rect[3] > fh + 1e-9 {
                    return err(l.no, format!("mark ragt über die Fläche hinaus (Fläche ist {fw} x {fh})"));
                }
                m.look.marks.push(crate::model::Mark {
                    bone: bone.clone(),
                    cube: cube.clone(),
                    face: *face,
                    rect: *rect,
                    color: *color,
                    glow: *glow,
                });
            }
            Stmt::Style { noise, edge, shade, density, fur, hue } => {
                if let Some(h) = hue {
                    m.look.hue = *h;
                }
                if let Some(f) = fur {
                    m.look.fur = *f;
                }
                if let Some(s) = shade {
                    m.look.shade = *s;
                }
                if let Some(d) = density {
                    m.look.density = *d;
                }
                if let Some(n) = noise {
                    m.look.noise = *n;
                }
                if let Some(e) = edge {
                    m.look.edge = *e;
                }
            }
            Stmt::Paint { bone, cube, faces, color, glow } => {
                let Some(b) = m.bone(bone) else {
                    return err(l.no, format!("Bone «{bone}» zum Bemalen gibt es (noch) nicht.{}", crate::did_you_mean(bone, m.bones.iter().map(|b| b.name.as_str()))));
                };
                let cubes: Vec<String> = match cube {
                    Some(c) if b.cubes.iter().any(|x| &x.name == c) => vec![c.clone()],
                    Some(c) => return err(l.no, format!("Würfel «{c}» gibt es in Bone «{bone}» nicht.{}", crate::did_you_mean(c, b.cubes.iter().map(|x| x.name.as_str())))),
                    None => b.cubes.iter().map(|x| x.name.clone()).collect(),
                };
                for c in cubes {
                    let p = m.look.cube_paint.entry((bone.clone(), c.clone())).or_insert([None; 6]);
                    for f in faces {
                        p[f.index()] = Some(*color);
                    }
                    let g = m.look.cube_glow.entry((bone.clone(), c)).or_insert([false; 6]);
                    for f in faces {
                        g[f.index()] = *glow;
                    }
                }
            }
            Stmt::Bone { name, parent, pivot, rotation, color } => {
                if let Some(c) = color {
                    m.look.bone_colors.insert(name.clone(), *c);
                }
                if m.bone(name).is_some() {
                    return err(l.no, format!("Bone «{name}» gibt es schon"));
                }
                if let Some(p) = parent {
                    if p == name {
                        return err(l.no, format!("Bone «{name}» kann nicht sein eigener Parent sein"));
                    }
                    if m.bone(p).is_none() {
                        return err(l.no, format!("Parent «{p}» ist (noch) nicht definiert"));
                    }
                }
                m.bones.push(Bone {
                    name: name.clone(),
                    parent: parent.clone(),
                    pivot: *pivot,
                    rotation: *rotation,
                    cubes: Vec::new(),
                    locators: Vec::new(),
                    line: Some(l.no),
                });
            }
            Stmt::Cube(c) => {
                if m.bones.is_empty() {
                    return err(l.no, "Würfel braucht vorher einen bone");
                }
                for (a, v) in c.size.iter().enumerate() {
                    if *v < 0.0 {
                        return err(l.no, format!("size {} ist negativ", ["x", "y", "z"][a]));
                    }
                }
                let from = match &c.place {
                    Place::From(p) => *p,
                    Place::At(p) => [p[0] - c.size[0] / 2.0, p[1], p[2] - c.size[2] / 2.0],
                    Place::Rel { target, side, align, gap } => {
                        let t = find_cube(&m, target).map_err(|msg| BfError { line: l.no, msg })?;
                        let (tf, tt) = (t.from, t.to());
                        let mut from = [0.0; 3];
                        for a in 0..3 {
                            from[a] = (tf[a] + tt[a]) / 2.0 - c.size[a] / 2.0;
                        }
                        let a = side.axis();
                        from[a] = if side.positive() {
                            tt[a] + gap
                        } else {
                            tf[a] - c.size[a] - gap
                        };
                        for s in align {
                            if s.axis() == a {
                                return err(l.no, "align auf derselben Achse wie die Seite geht nicht");
                            }
                            let b = s.axis();
                            from[b] = if s.positive() { tt[b] - c.size[b] } else { tf[b] };
                        }
                        from
                    }
                };
                let bone = m.bones.last_mut().unwrap();
                if bone.cubes.iter().any(|x| x.name == c.name) {
                    return err(l.no, format!("Würfel «{}» gibt es in Bone «{}» schon", c.name, bone.name));
                }
                bone.cubes.push(Cube {
                    name: c.name.clone(),
                    from,
                    size: c.size,
                    pivot: c.pivot,
                    rotation: c.rotation,
                    inflate: c.inflate,
                    mirror: c.mirror,
                    uv: match (&c.uv, c.faces.is_empty()) {
                        (_, false) => Uv::PerFace(c.faces.clone()),
                        (Some(uv), true) => Uv::Box(*uv),
                        (None, true) => Uv::Auto,
                    },
                    line: Some(l.no),
                });
                if let Some(col) = c.color {
                    let key = (bone.name.clone(), c.name.clone());
                    m.look.cube_paint.insert(key, [Some(col); 6]);
                }
            }
            Stmt::Mirror { src, dst } => {
                let Some(s) = m.bone(src).cloned() else {
                    return err(l.no, format!("Bone «{src}» zum Spiegeln gibt es nicht.{}", crate::did_you_mean(src, m.bones.iter().map(|b| b.name.as_str()))));
                };
                if m.bone(dst).is_some() {
                    return err(l.no, format!("Bone «{dst}» gibt es schon"));
                }
                let parent = s.parent.as_ref().map(|p| {
                    mirrored
                        .iter()
                        .find(|(a, _)| a == p)
                        .map(|(_, b)| b.clone())
                        .unwrap_or_else(|| p.clone())
                });
                let cubes = s
                    .cubes
                    .iter()
                    .map(|c| Cube {
                        name: c.name.clone(),
                        from: [-(c.from[0] + c.size[0]) + 0.0, c.from[1], c.from[2]],
                        size: c.size,
                        pivot: c.pivot.map(mirror_point),
                        rotation: mirror_rot(c.rotation),
                        inflate: c.inflate,
                        mirror: !c.mirror,
                        uv: match &c.uv {
                            Uv::Box(uv) => Uv::Box(*uv),
                            _ => Uv::SharedWith(s.name.clone(), c.name.clone()),
                        },
                        line: Some(l.no),
                    })
                    .collect();
                m.bones.push(Bone {
                    name: dst.clone(),
                    parent,
                    pivot: mirror_point(s.pivot),
                    rotation: mirror_rot(s.rotation),
                    cubes,
                    locators: s
                        .locators
                        .iter()
                        .map(|lo| Locator {
                            name: lo.name.clone(),
                            offset: mirror_point(lo.offset),
                            rotation: lo.rotation.map(mirror_rot),
                        })
                        .collect(),
                    line: Some(l.no),
                });
                let copied: Vec<crate::model::Mark> = m
                    .look
                    .marks
                    .iter()
                    .filter(|mk| &mk.bone == src)
                    .map(|mk| {
                        let mut n = mk.clone();
                        n.bone = dst.clone();
                        n.face = match mk.face {
                            Face::PosX => Face::NegX,
                            Face::NegX => Face::PosX,
                            f => f,
                        };
                        n
                    })
                    .collect();
                m.look.marks.extend(copied);
                // colours follow the mirror; the mob's right (+x) becomes its left (-x)
                if let Some(c) = m.look.bone_colors.get(src).copied() {
                    m.look.bone_colors.insert(dst.clone(), c);
                }
                for c in &s.cubes {
                    if let Some(g) = m.look.cube_glow.get(&(src.clone(), c.name.clone())).copied() {
                        let mut q = g;
                        q.swap(Face::PosX.index(), Face::NegX.index());
                        m.look.cube_glow.insert((dst.clone(), c.name.clone()), q);
                    }
                    if let Some(p) = m.look.cube_paint.get(&(src.clone(), c.name.clone())).copied() {
                        let mut q = p;
                        q.swap(Face::PosX.index(), Face::NegX.index());
                        m.look.cube_paint.insert((dst.clone(), c.name.clone()), q);
                    }
                }
                mirrored.push((src.clone(), dst.clone()));
            }
            Stmt::UvAuto => {} // cubes without uv are always packed automatically
            Stmt::Locator { name, offset, rotation } => {
                let Some(bone) = m.bones.last_mut() else {
                    return err(l.no, "Locator braucht vorher einen bone");
                };
                if bone.locators.iter().any(|x| &x.name == name) {
                    return err(l.no, format!("Locator «{name}» gibt es in Bone «{}» schon", bone.name));
                }
                bone.locators.push(Locator { name: name.clone(), offset: *offset, rotation: *rotation });
            }
            Stmt::Anim { name, length, loop_mode, key } => {
                if m.animations.iter().any(|a| &a.name == name) {
                    return err(l.no, format!("Animation «{name}» gibt es schon"));
                }
                m.animations.push(Animation {
                    name: name.clone(),
                    length: *length,
                    loop_mode: *loop_mode,
                    tracks: Vec::new(),
                    sounds: Vec::new(),
                    events: Vec::new(),
                    json_key: key.clone(),
                    line: Some(l.no),
                });
            }
            Stmt::Key { bone, channel, time, value, ease } => {
                let a = current_anim(&mut m, l.no)?;
                check_time(a, *time, l.no)?;
                add_key(a, bone, *channel, Key { time: *time, value: *value, ease: ease.clone(), line: Some(l.no) }, l.no)?;
            }
            Stmt::Swing { bone, channel, axis, amp, phase, offset } => {
                let a = current_anim(&mut m, l.no)?;
                let len = a.length;
                const STEPS: usize = 8;
                for i in 0..=STEPS {
                    let f = i as f64 / STEPS as f64;
                    let mut v = if *channel == Channel::Scale { [1.0; 3] } else { [0.0; 3] };
                    v[*axis] = offset + amp * (std::f64::consts::TAU * (f + phase)).sin();
                    let v = v.map(|x| (x * 1000.0).round() / 1000.0 + 0.0);
                    let ease = if i == 0 { "linear" } else { "catmullrom" };
                    add_key(a, bone, *channel, Key { time: f * len, value: v, ease: ease.into(), line: Some(l.no) }, l.no)?;
                }
            }
            Stmt::Sound { time, id } => {
                let a = current_anim(&mut m, l.no)?;
                check_time(a, *time, l.no)?;
                if a.sounds.iter().any(|(t, _)| t == time) {
                    return err(l.no, "zu dieser Zeit gibt es schon einen Sound (GeckoLib erlaubt nur einen)");
                }
                a.sounds.push((*time, id.clone()));
            }
            Stmt::Event { time, text } => {
                let a = current_anim(&mut m, l.no)?;
                check_time(a, *time, l.no)?;
                match a.events.iter_mut().find(|(t, _)| t == time) {
                    // GeckoLib reads one string per timestamp: join with ';'
                    Some((_, s)) => {
                        s.push(';');
                        s.push_str(text);
                    }
                    None => a.events.push((*time, text.clone())),
                }
            }
        }
    }
    Ok(m)
}

fn current_anim(m: &mut Model, line: usize) -> Result<&mut Animation, BfError> {
    match m.animations.last_mut() {
        Some(a) => Ok(a),
        None => err(line, "vorher fehlt eine Zeile «anim <name> length <sekunden>»"),
    }
}

fn check_time(a: &Animation, t: f64, line: usize) -> Result<(), BfError> {
    if t < 0.0 || t > a.length + 1e-9 {
        return err(line, format!("Zeit {t} liegt ausserhalb der Animation (0 bis {})", a.length));
    }
    Ok(())
}

fn add_key(a: &mut Animation, bone: &str, channel: Channel, key: Key, line: usize) -> Result<(), BfError> {
    let idx = match a.tracks.iter().position(|t| t.bone == bone && t.channel == channel) {
        Some(i) => i,
        None => {
            a.tracks.push(Track { bone: bone.to_string(), channel, keys: Vec::new() });
            a.tracks.len() - 1
        }
    };
    let track = &mut a.tracks[idx];
    if track.keys.iter().any(|k| (k.time - key.time).abs() < 1e-9) {
        return err(line, format!("{bone} {}: zur Zeit {} gibt es schon einen Keyframe", channel.json_key(), key.time));
    }
    let pos = track.keys.iter().position(|k| k.time > key.time).unwrap_or(track.keys.len());
    track.keys.insert(pos, key);
    Ok(())
}

/// Mirror across the YZ plane (x -> -x).
fn mirror_point(p: Vec3) -> Vec3 {
    [-p[0] + 0.0, p[1], p[2]] // + 0.0 turns -0 into 0
}

/// Rotation mirrored across the YZ plane: rotations about y and z change direction.
fn mirror_rot(r: Vec3) -> Vec3 {
    [r[0], -r[1] + 0.0, -r[2] + 0.0]
}

fn find_cube<'a>(m: &'a Model, r: &CubeRef) -> Result<&'a Cube, String> {
    match &r.bone {
        Some(b) => {
            let bone = m.bone(b).ok_or_else(|| format!("Bone «{b}» im Bezug gibt es (noch) nicht.{}", crate::did_you_mean(b, m.bones.iter().map(|x| x.name.as_str()))))?;
            bone.cubes
                .iter()
                .find(|c| c.name == r.cube)
                .ok_or_else(|| format!("Würfel «{}» gibt es in Bone «{b}» nicht.{}", r.cube, crate::did_you_mean(&r.cube, bone.cubes.iter().map(|c| c.name.as_str()))))
        }
        None => {
            let hits: Vec<&Cube> = m
                .bones
                .iter()
                .flat_map(|b| b.cubes.iter())
                .filter(|c| c.name == r.cube)
                .collect();
            match hits.len() {
                0 => Err(format!("Würfel «{}» gibt es (noch) nicht.{}", r.cube, crate::did_you_mean(&r.cube, m.bones.iter().flat_map(|b| b.cubes.iter()).map(|c| c.name.as_str())))),
                1 => Ok(hits[0]),
                _ => Err(format!("Würfel «{}» ist mehrdeutig, schreib bone.würfel", r.cube)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;

    fn model(src: &str) -> Model {
        build(&parse(src).unwrap()).unwrap()
    }

    #[test]
    fn at_is_bottom_center() {
        let m = model("bone b\ncube c size 8 12 4 at 0 12 0");
        assert_eq!(m.bones[0].cubes[0].from, [-4.0, 12.0, -2.0]);
    }

    #[test]
    fn above_sits_flush_and_centered() {
        let m = model("bone b\ncube t size 8 12 4 at 0 12 0\nbone h parent b\ncube s size 8 8 8 above b.t");
        assert_eq!(m.bones[1].cubes[0].from, [-4.0, 24.0, -4.0]);
    }

    #[test]
    fn beside_with_align_top() {
        let m = model("bone b\ncube t size 8 12 4 at 0 12 0\nbone a\ncube arm size 4 10 4 on t -x align top");
        let c = &m.bones[1].cubes[0];
        assert_eq!(c.from, [-8.0, 14.0, -2.0]);
        assert_eq!(c.to(), [-4.0, 24.0, 2.0]);
    }

    #[test]
    fn gap_moves_away() {
        let m = model("bone b\ncube t size 2 2 2 from 0 0 0\ncube u size 2 2 2 on t +z gap 1");
        assert_eq!(m.bones[0].cubes[1].from, [0.0, 0.0, 3.0]);
    }

    #[test]
    fn mirror_flips_x_and_shares_uv() {
        let m = model(
            "bone body pivot 0 12 0\ncube t size 8 12 4 at 0 12 0\n\
             bone r parent body pivot -6 22 0 rotate 0 10 5\ncube arm size 4 12 4 on body.t -x align top\n\
             mirror r -> l",
        );
        let l = m.bone("l").unwrap();
        assert_eq!(l.pivot, [6.0, 22.0, 0.0]);
        assert_eq!(l.rotation, [0.0, -10.0, -5.0]);
        assert_eq!(l.parent.as_deref(), Some("body"));
        assert_eq!(l.cubes[0].from, [4.0, 12.0, -2.0]);
        assert!(l.cubes[0].mirror);
        assert_eq!(l.cubes[0].uv, Uv::SharedWith("r".into(), "arm".into()));
    }

    #[test]
    fn mirrored_child_follows_mirrored_parent() {
        let m = model("bone r\nbone rf parent r\nmirror r -> l\nmirror rf -> lf");
        assert_eq!(m.bone("lf").unwrap().parent.as_deref(), Some("l"));
    }

    #[test]
    fn errors() {
        let e = |s: &str| build(&parse(s).unwrap()).unwrap_err();
        assert!(e("cube c size 1 1 1 at 0 0 0").msg.contains("vorher einen bone"));
        assert!(e("bone a\nbone a").msg.contains("schon"));
        assert!(e("bone a parent x").msg.contains("nicht definiert"));
        assert!(e("bone a\ncube c size 1 1 1 above nope").msg.contains("gibt es (noch) nicht"));
        assert!(e("bone a\ncube c size 1 1 1 at 0 0 0\ncube d size 1 1 1 on c top align bottom").msg.contains("derselben Achse"));
        assert!(e("bone a\ncube c size -1 1 1 at 0 0 0").msg.contains("negativ"));
        assert_eq!(e("bone a\n\ncube c size 1 1 1 above x").line, 3);
    }
}
