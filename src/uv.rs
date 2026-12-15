//! Automatic box-UV packing.

use crate::model::{Model, Uv};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.w > 0
            && self.h > 0
            && o.w > 0
            && o.h > 0
            && self.x < o.x + o.w
            && o.x < self.x + self.w
            && self.y < o.y + o.h
            && o.y < self.y + self.h
    }
}

/// Assigns box UV to every cube with `Uv::Auto`, keeping manual UVs where they are,
/// then resolves `Uv::SharedWith`. Fails if the texture is too small.
pub fn assign(m: &mut Model) -> Result<(), String> {
    let mut used: Vec<Rect> = Vec::new();
    for b in &m.bones {
        for c in &b.cubes {
            if let Uv::Box([u, v]) = c.uv {
                let (w, h) = c.box_uv_footprint();
                used.push(Rect { x: u.max(0.0) as u32, y: v.max(0.0) as u32, w, h });
            }
        }
    }

    let mut todo: Vec<(usize, usize, u32, u32)> = Vec::new();
    for (bi, b) in m.bones.iter().enumerate() {
        for (ci, c) in b.cubes.iter().enumerate() {
            if c.uv == Uv::Auto {
                let (w, h) = c.box_uv_footprint();
                todo.push((bi, ci, w, h));
            }
        }
    }
    // big first: taller, then wider; stable so equal cubes keep file order
    todo.sort_by(|a, b| (b.3, b.2).cmp(&(a.3, a.2)));

    for (bi, ci, w, h) in todo {
        let spot = find_spot(&used, w, h, m.tex_w, m.tex_h).ok_or_else(|| {
            format!(
                "Box-UV für Würfel «{}.{}» ({}x{} Texel) passt nicht mehr in die Textur {}x{}. \
                 Grössere Textur wählen, z. B. texture {}x{}",
                m.bones[bi].name,
                m.bones[bi].cubes[ci].name,
                w,
                h,
                m.tex_w,
                m.tex_h,
                m.tex_w * 2,
                m.tex_h * 2
            )
        })?;
        used.push(spot);
        m.bones[bi].cubes[ci].uv = Uv::Box([spot.x as f64, spot.y as f64]);
    }

    // resolve shared UVs (mirrored limbs reuse the source texture)
    let snapshot = m.clone();
    for b in &mut m.bones {
        for c in &mut b.cubes {
            if let Uv::SharedWith(sb, sc) = &c.uv {
                let src = snapshot
                    .bone(sb)
                    .and_then(|b| b.cubes.iter().find(|c| &c.name == sc))
                    .ok_or_else(|| format!("Quelle {sb}.{sc} für geteilte UV fehlt"))?;
                match src.uv {
                    Uv::Box(uv) => c.uv = Uv::Box(uv),
                    _ => return Err(format!("Quelle {sb}.{sc} hat keine Box-UV")),
                }
            }
        }
    }
    Ok(())
}

fn find_spot(used: &[Rect], w: u32, h: u32, tw: u32, th: u32) -> Option<Rect> {
    if w == 0 || h == 0 {
        return Some(Rect { x: 0, y: 0, w, h });
    }
    if w > tw || h > th {
        return None;
    }
    for y in 0..=(th - h) {
        let mut x = 0;
        while x <= tw - w {
            let r = Rect { x, y, w, h };
            match used.iter().find(|o| o.overlaps(&r)) {
                // jump past the blocking rect instead of stepping one texel
                Some(o) => x = o.x + o.w,
                None => return Some(r),
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::build;
    use crate::parse::parse;

    fn packed(src: &str) -> Result<Model, String> {
        let mut m = build(&parse(src).unwrap()).unwrap();
        assign(&mut m).map(|_| m)
    }

    #[test]
    fn footprint_matches_box_uv_formula() {
        let m = packed("bone b\ncube c size 8 12 4 at 0 0 0").unwrap();
        assert_eq!(m.bones[0].cubes[0].box_uv_footprint(), (24, 16));
    }

    #[test]
    fn no_overlaps_and_inside_texture() {
        let m = packed(
            "texture 64x64\nbone b\ncube t size 8 12 4 at 0 0 0\ncube h size 8 8 8 at 0 20 0\n\
             cube a size 4 12 4 at 6 0 0\ncube l size 4 12 4 at -6 0 0",
        )
        .unwrap();
        let rects: Vec<Rect> = m.bones[0]
            .cubes
            .iter()
            .map(|c| {
                let Uv::Box([u, v]) = c.uv else { panic!() };
                let (w, h) = c.box_uv_footprint();
                Rect { x: u as u32, y: v as u32, w, h }
            })
            .collect();
        for (i, a) in rects.iter().enumerate() {
            assert!(a.x + a.w <= 64 && a.y + a.h <= 64);
            for b in &rects[i + 1..] {
                assert!(!a.overlaps(b), "{a:?} {b:?}");
            }
        }
    }

    #[test]
    fn respects_manual_uv() {
        let m = packed("texture 32x32\nbone b\ncube m size 2 2 2 at 0 0 0 uv 0 0\ncube a size 2 2 2 at 5 0 0").unwrap();
        assert_eq!(m.bones[0].cubes[1].uv, Uv::Box([8.0, 0.0]));
    }

    #[test]
    fn mirrored_cube_gets_same_uv() {
        let m = packed("bone r\ncube arm size 4 12 4 at -6 0 0\nmirror r -> l").unwrap();
        assert_eq!(m.bones[0].cubes[0].uv, m.bones[1].cubes[0].uv);
    }

    #[test]
    fn too_small_texture_suggests_bigger() {
        let e = packed("texture 16x16\nbone b\ncube c size 8 12 4 at 0 0 0").unwrap_err();
        assert!(e.contains("texture 32x32"), "{e}");
    }
}
