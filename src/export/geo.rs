//! Bedrock `.geo.json` (format 1.12.0) as GeckoLib 4 and 5 read it.
//! Writing flips X (positions) and X/Y (rotations); reading flips them back.
//! See docs/formats.md §1.3.

use serde_json::{json, Map, Value};

use crate::model::{Bone, Cube, FaceUv, Locator, Model, Uv, Vec3, BEDROCK_FACES};

fn num(v: f64) -> Value {
    let v = if v == 0.0 { 0.0 } else { v }; // no "-0"
    if v.fract() == 0.0 && v.abs() < 1e15 {
        json!(v as i64)
    } else {
        json!((v * 1_000_000.0).round() / 1_000_000.0)
    }
}

fn vec(v: Vec3) -> Value {
    json!([num(v[0]), num(v[1]), num(v[2])])
}

// `+ 0.0` turns -0 into 0
fn flip_pos(p: Vec3) -> Vec3 {
    [-p[0] + 0.0, p[1], p[2]]
}

fn flip_rot(r: Vec3) -> Vec3 {
    [-r[0] + 0.0, -r[1] + 0.0, r[2]]
}

pub fn to_json(m: &Model) -> Value {
    let (mut max_xz, mut min_y, mut max_y) = (0.0f64, 0.0f64, 0.0f64);
    for c in m.bones.iter().flat_map(|b| &b.cubes) {
        let to = c.to();
        max_xz = max_xz.max(c.from[0].abs()).max(to[0].abs()).max(c.from[2].abs()).max(to[2].abs());
        min_y = min_y.min(c.from[1]);
        max_y = max_y.max(to[1]);
    }
    let vb_w = ((max_xz * 2.0) / 16.0).ceil() + 1.0;
    let vb_h = ((max_y - min_y) / 16.0).ceil() + 1.0;

    let bones: Vec<Value> = m.bones.iter().map(bone_json).collect();
    json!({
        "format_version": "1.12.0",
        "minecraft:geometry": [{
            "description": {
                "identifier": format!("geometry.{}", m.name),
                "texture_width": m.tex_w,
                "texture_height": m.tex_h,
                "visible_bounds_width": num(vb_w),
                "visible_bounds_height": num(vb_h),
                "visible_bounds_offset": [0, num(vb_h / 2.0), 0]
            },
            "bones": bones
        }]
    })
}

fn bone_json(b: &Bone) -> Value {
    let mut o = Map::new();
    o.insert("name".into(), json!(b.name));
    if let Some(p) = &b.parent {
        o.insert("parent".into(), json!(p));
    }
    o.insert("pivot".into(), vec(flip_pos(b.pivot)));
    if b.rotation.iter().any(|v| *v != 0.0) {
        o.insert("rotation".into(), vec(flip_rot(b.rotation)));
    }
    if !b.cubes.is_empty() {
        o.insert("cubes".into(), Value::Array(b.cubes.iter().map(cube_json).collect()));
    }
    if !b.locators.is_empty() {
        let mut ls = Map::new();
        for l in &b.locators {
            let v = match l.rotation {
                // object form needs both keys (formats.md §1.2)
                Some(r) => json!({ "offset": vec(flip_pos(l.offset)), "rotation": vec(flip_rot(r)) }),
                None => vec(flip_pos(l.offset)),
            };
            ls.insert(l.name.clone(), v);
        }
        o.insert("locators".into(), Value::Object(ls));
    }
    Value::Object(o)
}

fn cube_json(c: &Cube) -> Value {
    let mut o = Map::new();
    o.insert("origin".into(), vec([-(c.from[0] + c.size[0]), c.from[1], c.from[2]]));
    o.insert("size".into(), vec(c.size));
    if c.is_rotated() {
        // GeckoLib uses [0,0,0] when the pivot is missing, so always write it (formats.md §1.4)
        let center = [
            c.from[0] + c.size[0] / 2.0,
            c.from[1] + c.size[1] / 2.0,
            c.from[2] + c.size[2] / 2.0,
        ];
        o.insert("pivot".into(), vec(flip_pos(c.pivot.unwrap_or(center))));
        o.insert("rotation".into(), vec(flip_rot(c.rotation)));
    }
    if c.inflate != 0.0 {
        o.insert("inflate".into(), num(c.inflate));
    }
    if c.mirror {
        o.insert("mirror".into(), json!(true));
    }
    match &c.uv {
        Uv::Box([u, v]) => {
            o.insert("uv".into(), json!([num(*u), num(*v)]));
        }
        Uv::PerFace(faces) => {
            let mut m = Map::new();
            for f in faces {
                let mut e = Map::new();
                e.insert("uv".into(), json!([num(f.uv[0]), num(f.uv[1])]));
                // always written: GeckoLib 5 may fail without it (formats.md §2.3)
                e.insert("uv_size".into(), json!([num(f.size[0]), num(f.size[1])]));
                if f.rotation != 0 {
                    e.insert("uv_rotation".into(), json!(f.rotation));
                }
                m.insert(f.name.clone(), Value::Object(e));
            }
            o.insert("uv".into(), Value::Object(m));
        }
        Uv::Auto | Uv::SharedWith(..) => {}
    }
    Value::Object(o)
}

/// Pretty JSON like Blockbench writes it: objects indented, short number arrays on one line.
pub fn pretty(v: &Value) -> String {
    fn write(v: &Value, ind: usize, out: &mut String) {
        match v {
            Value::Array(a) if a.iter().all(|x| !x.is_object() && !x.is_array()) => {
                out.push('[');
                for (i, x) in a.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    out.push_str(&x.to_string());
                }
                out.push(']');
            }
            Value::Array(a) => {
                out.push_str("[\n");
                for (i, x) in a.iter().enumerate() {
                    out.push_str(&"\t".repeat(ind + 1));
                    write(x, ind + 1, out);
                    out.push_str(if i + 1 < a.len() { ",\n" } else { "\n" });
                }
                out.push_str(&"\t".repeat(ind));
                out.push(']');
            }
            Value::Object(o) => {
                out.push_str("{\n");
                for (i, (k, x)) in o.iter().enumerate() {
                    out.push_str(&"\t".repeat(ind + 1));
                    out.push_str(&Value::String(k.clone()).to_string());
                    out.push_str(": ");
                    write(x, ind + 1, out);
                    out.push_str(if i + 1 < o.len() { ",\n" } else { "\n" });
                }
                out.push_str(&"\t".repeat(ind));
                out.push('}');
            }
            other => out.push_str(&other.to_string()),
        }
    }
    let mut s = String::new();
    write(v, 0, &mut s);
    s.push('\n');
    s
}

fn read_vec(v: Option<&Value>) -> Result<Vec3, String> {
    match v {
        None => Ok([0.0; 3]),
        Some(Value::Array(a)) if a.len() == 3 => {
            let mut out = [0.0; 3];
            for (i, x) in a.iter().enumerate() {
                out[i] = x.as_f64().ok_or("Zahl erwartet")?;
            }
            Ok(out)
        }
        Some(other) => Err(format!("[x, y, z] erwartet, gefunden: {other}")),
    }
}

/// Reads a `.geo.json` back into editor space, so `check` also works on existing models.
pub fn from_json(v: &Value) -> Result<Model, String> {
    let geo = v
        .get("minecraft:geometry")
        .and_then(|g| g.as_array())
        .and_then(|g| g.first())
        .ok_or("«minecraft:geometry» fehlt oder ist leer")?;
    let desc = geo.get("description");
    let name = desc
        .and_then(|d| d.get("identifier"))
        .and_then(|i| i.as_str())
        .map(|s| s.trim_start_matches("geometry.").to_string())
        .unwrap_or_else(|| "model".into());
    let tex = |k: &str| desc.and_then(|d| d.get(k)).and_then(|x| x.as_u64()).unwrap_or(16) as u32;
    let mut m = Model {
        name,
        tex_w: tex("texture_width"),
        tex_h: tex("texture_height"),
        bones: Vec::new(),
        has_mesh: false,
        animations: Vec::new(),
        look: Default::default(),
    };
    for b in geo.get("bones").and_then(|b| b.as_array()).into_iter().flatten() {
        let bname = b.get("name").and_then(|n| n.as_str()).ok_or("Bone ohne Namen")?.to_string();
        if b.get("poly_mesh").is_some() || b.get("texture_meshes").is_some() {
            m.has_mesh = true;
        }
        let bone_mirror = b.get("mirror").and_then(|x| x.as_bool()).unwrap_or(false);
        let bone_inflate = b.get("inflate").and_then(|x| x.as_f64()).unwrap_or(0.0);
        let mut cubes = Vec::new();
        for (i, c) in b.get("cubes").and_then(|c| c.as_array()).into_iter().flatten().enumerate() {
            let origin = read_vec(c.get("origin")).map_err(|e| format!("{bname}: {e}"))?;
            let size = read_vec(c.get("size")).map_err(|e| format!("{bname}: {e}"))?;
            let rotation = flip_rot(read_vec(c.get("rotation")).map_err(|e| format!("{bname}: {e}"))?);
            let pivot = match c.get("pivot") {
                Some(p) => Some(flip_pos(read_vec(Some(p)).map_err(|e| format!("{bname}: {e}"))?)),
                // GeckoLib rotates around [0,0,0] when the pivot is missing (formats.md §1.4)
                None if rotation.iter().any(|v| *v != 0.0) => Some([0.0; 3]),
                None => None,
            };
            let uv = match c.get("uv") {
                Some(Value::Array(a)) if a.len() == 2 => {
                    Uv::Box([a[0].as_f64().unwrap_or(0.0), a[1].as_f64().unwrap_or(0.0)])
                }
                Some(Value::Object(faces)) => {
                    let mut list = Vec::new();
                    for name in BEDROCK_FACES {
                        let Some(f) = faces.get(name) else { continue };
                        let pair = |k: &str| -> [f64; 2] {
                            f.get(k)
                                .and_then(|x| x.as_array())
                                .map(|a| [a.first().and_then(|v| v.as_f64()).unwrap_or(0.0), a.get(1).and_then(|v| v.as_f64()).unwrap_or(0.0)])
                                .unwrap_or([0.0; 2])
                        };
                        list.push(FaceUv {
                            name: name.to_string(),
                            uv: pair("uv"),
                            size: pair("uv_size"),
                            rotation: f.get("uv_rotation").and_then(|x| x.as_i64()).unwrap_or(0),
                        });
                    }
                    Uv::PerFace(list)
                }
                _ => Uv::Box([0.0, 0.0]),
            };
            cubes.push(Cube {
                name: format!("cube{}", i + 1),
                from: [-(origin[0] + size[0]) + 0.0, origin[1], origin[2]],
                size,
                pivot,
                rotation,
                inflate: c.get("inflate").and_then(|x| x.as_f64()).unwrap_or(bone_inflate),
                mirror: c.get("mirror").and_then(|x| x.as_bool()).unwrap_or(bone_mirror),
                uv,
                line: None,
            });
        }
        let mut locators = Vec::new();
        if let Some(Value::Object(ls)) = b.get("locators") {
            for (name, l) in ls {
                let (offset, rot) = match l {
                    Value::Object(o) => (read_vec(o.get("offset"))?, Some(flip_rot(read_vec(o.get("rotation"))?))),
                    other => (read_vec(Some(other))?, None),
                };
                locators.push(Locator { name: name.clone(), offset: flip_pos(offset), rotation: rot });
            }
        }
        m.bones.push(Bone {
            name: bname.clone(),
            parent: b.get("parent").and_then(|p| p.as_str()).map(String::from),
            pivot: flip_pos(read_vec(b.get("pivot")).map_err(|e| format!("{bname}: {e}"))?),
            rotation: flip_rot(read_vec(b.get("rotation")).map_err(|e| format!("{bname}: {e}"))?),
            cubes,
            locators,
            line: None,
        });
    }
    Ok(m)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{layout::build, parse::parse, uv::assign};

    fn geo(src: &str) -> (Model, Value) {
        let mut m = build(&parse(src).unwrap()).unwrap();
        assign(&mut m).unwrap();
        let j = to_json(&m);
        (m, j)
    }

    #[test]
    fn flips_x_like_blockbench() {
        let (_, j) = geo("model t\nbone arm pivot -6 22 0 rotate 10 20 30\ncube c size 4 12 4 from -8 12 -2");
        let b = &j["minecraft:geometry"][0]["bones"][0];
        assert_eq!(b["pivot"], json!([6, 22, 0]));
        assert_eq!(b["rotation"], json!([-10, -20, 30]));
        // origin.x = -(from.x + size.x) = -(-8 + 4) = 4
        assert_eq!(b["cubes"][0]["origin"], json!([4, 12, -2]));
        assert_eq!(j["format_version"], json!("1.12.0"));
        assert_eq!(j["minecraft:geometry"][0]["description"]["identifier"], json!("geometry.t"));
    }

    #[test]
    fn rotated_cube_always_has_pivot() {
        let (_, j) = geo("bone b\ncube c size 2 2 2 from 0 0 0 rotate 0 45 0");
        let c = &j["minecraft:geometry"][0]["bones"][0]["cubes"][0];
        assert_eq!(c["pivot"], json!([-1, 1, 1]));
        assert_eq!(c["rotation"], json!([0, -45, 0]));
    }

    #[test]
    fn unrotated_cube_has_no_pivot_and_fraction_rounding() {
        let (_, j) = geo("bone b\ncube c size 1.5 2 2 from 0.25 0 0 inflate 0.1");
        let c = &j["minecraft:geometry"][0]["bones"][0]["cubes"][0];
        assert!(c.get("pivot").is_none());
        assert_eq!(c["origin"], json!([-1.75, 0, 0]));
        assert_eq!(c["inflate"], json!(0.1));
    }

    #[test]
    fn round_trip_keeps_geometry() {
        let (m, j) = geo(
            "model rt\ntexture 64x64\nbone body pivot 0 12 0\ncube t size 8 12 4 at 0 12 0\n\
             bone r parent body pivot -6 22 0 rotate 5 10 15\ncube a size 4 12 4 on body.t -x align top rotate 0 0 10 pivot -6 22 0\n\
             mirror r -> l",
        );
        let back = from_json(&j).unwrap();
        assert_eq!(back.tex_w, 64);
        for (a, b) in m.bones.iter().zip(&back.bones) {
            assert_eq!(a.name, b.name);
            assert_eq!(a.parent, b.parent);
            assert_eq!(a.pivot, b.pivot);
            assert_eq!(a.rotation, b.rotation);
            for (ca, cb) in a.cubes.iter().zip(&b.cubes) {
                assert_eq!(ca.from, cb.from);
                assert_eq!(ca.size, cb.size);
                assert_eq!(ca.rotation, cb.rotation);
                assert_eq!(ca.mirror, cb.mirror);
                assert_eq!(ca.uv, cb.uv);
            }
        }
    }
}
