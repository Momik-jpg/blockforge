//! glTF 2.0 binary (.glb) and Wavefront OBJ export (Blockbench "Export glTF/OBJ"), so models go
//! to Blender, three.js, Godot, Unity or a web page. glb keeps the bone hierarchy as nodes, the
//! texture (nearest filtering, alpha cutout), the glow layer as emissive texture and all
//! animations (sampled at a fixed rate, GeckoLib semantics: animated rotation is added to the
//! rest rotation as Euler angles). 1 block = 1 metre / 16 model pixels.

use serde_json::{json, Value};

use crate::anim;
use crate::geom::{self, cross, dot, sub};
use crate::model::{LoopMode, Model, Vec3};
use crate::render::Pose;
use crate::texture::{self, Texture};

const S: f64 = 1.0 / 16.0;

/// Quaternion (x, y, z, w) of the GeckoLib rotation Rz*Ry*Rx (degrees).
pub fn quat_zyx(r: Vec3) -> [f64; 4] {
    let h = |d: f64| d.to_radians() / 2.0;
    let (x, y, z) = (h(r[0]), h(r[1]), h(r[2]));
    let qx = [x.sin(), 0.0, 0.0, x.cos()];
    let qy = [0.0, y.sin(), 0.0, y.cos()];
    let qz = [0.0, 0.0, z.sin(), z.cos()];
    qmul(qz, qmul(qy, qx))
}

fn qmul(a: [f64; 4], b: [f64; 4]) -> [f64; 4] {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}

struct Bin {
    data: Vec<u8>,
    views: Vec<Value>,
    accessors: Vec<Value>,
}

impl Bin {
    fn align(&mut self) {
        while self.data.len() % 4 != 0 {
            self.data.push(0);
        }
    }
    fn floats(&mut self, v: &[f32], kind: &str, target: Option<u32>, minmax: bool) -> usize {
        self.align();
        let off = self.data.len();
        for x in v {
            self.data.extend_from_slice(&x.to_le_bytes());
        }
        let mut view = json!({"buffer": 0, "byteOffset": off, "byteLength": v.len() * 4});
        if let Some(t) = target {
            view["target"] = json!(t);
        }
        self.views.push(view);
        let comps = match kind { "SCALAR" => 1, "VEC2" => 2, "VEC3" => 3, _ => 4 };
        let mut acc = json!({"bufferView": self.views.len() - 1, "componentType": 5126, "count": v.len() / comps, "type": kind});
        if minmax {
            let mut lo = vec![f32::MAX; comps];
            let mut hi = vec![f32::MIN; comps];
            for (i, x) in v.iter().enumerate() {
                lo[i % comps] = lo[i % comps].min(*x);
                hi[i % comps] = hi[i % comps].max(*x);
            }
            acc["min"] = json!(lo);
            acc["max"] = json!(hi);
        }
        self.accessors.push(acc);
        self.accessors.len() - 1
    }
    fn indices(&mut self, v: &[u32]) -> usize {
        self.align();
        let off = self.data.len();
        for x in v {
            self.data.extend_from_slice(&x.to_le_bytes());
        }
        self.views.push(json!({"buffer": 0, "byteOffset": off, "byteLength": v.len() * 4, "target": 34963}));
        self.accessors.push(json!({"bufferView": self.views.len() - 1, "componentType": 5125, "count": v.len(), "type": "SCALAR"}));
        self.accessors.len() - 1
    }
    fn bytes(&mut self, b: &[u8]) -> usize {
        self.align();
        let off = self.data.len();
        self.data.extend_from_slice(b);
        self.views.push(json!({"buffer": 0, "byteOffset": off, "byteLength": b.len()}));
        self.views.len() - 1
    }
}

/// Geometry of one bone in its node frame: positions, normals, uvs, indices.
fn bone_mesh(m: &Model, bi: usize) -> (Vec<f32>, Vec<f32>, Vec<f32>, Vec<u32>) {
    // rest pose with the bone's own rest rotation removed: vertex_node = vertex_model - pivot
    let mut flat = m.clone();
    for b in flat.bones.iter_mut() {
        b.rotation = [0.0; 3];
    }
    let pivot = m.bones[bi].pivot;
    let (mut pos, mut nrm, mut uv, mut idx) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for q in geom::quads(&flat, &Pose::new()).into_iter().filter(|q| q.bone == bi) {
        let Some(quv) = q.uv else { continue };
        if geom::len(q.n) < 0.5 {
            continue;
        }
        let base = (pos.len() / 3) as u32;
        for k in 0..4 {
            let p = sub(q.p[k], pivot);
            pos.extend([(p[0] * S) as f32, (p[1] * S) as f32, (p[2] * S) as f32]);
            nrm.extend([q.n[0] as f32, q.n[1] as f32, q.n[2] as f32]);
            uv.extend([(quv[k][0] / m.tex_w.max(1) as f64) as f32, (quv[k][1] / m.tex_h.max(1) as f64) as f32]);
        }
        let tri_n = cross(sub(q.p[1], q.p[0]), sub(q.p[2], q.p[0]));
        if dot(tri_n, q.n) >= 0.0 {
            idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
        } else {
            idx.extend([base, base + 2, base + 1, base, base + 3, base + 2]);
        }
    }
    (pos, nrm, uv, idx)
}

/// Builds the .glb bytes. `fps` = sampling rate of animations.
pub fn to_glb(m: &Model, tex: &Texture, fps: f64) -> anyhow::Result<Vec<u8>> {
    let mut bin = Bin { data: Vec::new(), views: Vec::new(), accessors: Vec::new() };
    let png = texture::encode_png(tex)?;
    let img_view = bin.bytes(&png);
    let mut images = vec![json!({"bufferView": img_view, "mimeType": "image/png"})];
    let mut textures = vec![json!({"source": 0, "sampler": 0})];
    let mut material = json!({
        "name": m.name,
        "pbrMetallicRoughness": {"baseColorTexture": {"index": 0}, "metallicFactor": 0.0, "roughnessFactor": 1.0},
        "alphaMode": "MASK", "alphaCutoff": 0.5, "doubleSided": true
    });
    if let Some(g) = crate::scene::glow_layer(tex) {
        let gv = bin.bytes(&texture::encode_png(&g)?);
        images.push(json!({"bufferView": gv, "mimeType": "image/png"}));
        textures.push(json!({"source": 1, "sampler": 0}));
        material["emissiveTexture"] = json!({"index": 1});
        material["emissiveFactor"] = json!([1.0, 1.0, 1.0]);
    }
    let mut nodes: Vec<Value> = Vec::new();
    let mut meshes: Vec<Value> = Vec::new();
    for (bi, b) in m.bones.iter().enumerate() {
        let pp = b.parent.as_ref().and_then(|p| m.bone(p)).map(|p| p.pivot).unwrap_or([0.0; 3]);
        let t = sub(b.pivot, pp);
        let mut node = json!({
            "name": b.name,
            "translation": [t[0] * S, t[1] * S, t[2] * S],
            "rotation": quat_zyx(b.rotation),
        });
        let (pos, nrm, uv, idx) = bone_mesh(m, bi);
        if !idx.is_empty() {
            let a_pos = bin.floats(&pos, "VEC3", Some(34962), true);
            let a_nrm = bin.floats(&nrm, "VEC3", Some(34962), false);
            let a_uv = bin.floats(&uv, "VEC2", Some(34962), false);
            let a_idx = bin.indices(&idx);
            meshes.push(json!({"name": b.name, "primitives": [{
                "attributes": {"POSITION": a_pos, "NORMAL": a_nrm, "TEXCOORD_0": a_uv},
                "indices": a_idx, "material": 0
            }]}));
            node["mesh"] = json!(meshes.len() - 1);
        }
        let kids: Vec<usize> = m.bones.iter().enumerate().filter(|(_, c)| c.parent.as_deref() == Some(&b.name)).map(|(i, _)| i).collect();
        if !kids.is_empty() {
            node["children"] = json!(kids);
        }
        nodes.push(node);
    }
    // locators become empty child nodes of their bone
    for (bi, b) in m.bones.iter().enumerate() {
        for l in &b.locators {
            let lt = sub(l.offset, b.pivot);
            nodes.push(json!({"name": format!("locator_{}", l.name), "translation": [lt[0] * S, lt[1] * S, lt[2] * S]}));
            let li = nodes.len() - 1;
            let mut k: Vec<Value> = nodes[bi].get("children").and_then(|c| c.as_array().cloned()).unwrap_or_default();
            k.push(json!(li));
            nodes[bi]["children"] = json!(k);
        }
    }
    let roots: Vec<usize> = m.bones.iter().enumerate().filter(|(_, b)| b.parent.as_ref().is_none_or(|p| m.bone(p).is_none())).map(|(i, _)| i).collect();

    // animations
    let mut anims = Vec::new();
    for a in &m.animations {
        let len = a.length.max(1.0 / fps);
        let n = ((len * fps).round() as usize).max(1) + 1;
        let times: Vec<f32> = (0..n).map(|i| (i as f64 * len / (n - 1) as f64) as f32).collect();
        let a_time = bin.floats(&times, "SCALAR", None, true);
        let mut channels = Vec::new();
        let mut samplers = Vec::new();
        let animated: std::collections::BTreeSet<&str> = a.tracks.iter().map(|t| t.bone.as_str()).collect();
        for bn in animated {
            let Some(bi) = m.bone_index(bn) else { continue };
            let b = &m.bones[bi];
            let pp = b.parent.as_ref().and_then(|p| m.bone(p)).map(|p| p.pivot).unwrap_or([0.0; 3]);
            let has = |c| a.tracks.iter().any(|t| t.bone == bn && t.channel == c);
            let poses: Vec<Pose> = times.iter().map(|t| {
                let tt = if a.loop_mode == LoopMode::Loop { (*t as f64).min(len - 1e-9) } else { *t as f64 };
                anim::pose_at(a, tt)
            }).collect();
            let get = |p: &Pose| p.get(bn).copied().unwrap_or_default();
            if has(crate::model::Channel::Rotation) {
                let v: Vec<f32> = poses.iter().flat_map(|p| {
                    let r = get(p).rot;
                    quat_zyx([b.rotation[0] + r[0], b.rotation[1] + r[1], b.rotation[2] + r[2]]).map(|x| x as f32)
                }).collect();
                let acc = bin.floats(&v, "VEC4", None, false);
                samplers.push(json!({"input": a_time, "output": acc, "interpolation": "LINEAR"}));
                channels.push(json!({"sampler": samplers.len() - 1, "target": {"node": bi, "path": "rotation"}}));
            }
            if has(crate::model::Channel::Position) {
                let v: Vec<f32> = poses.iter().flat_map(|p| {
                    let o = get(p).pos;
                    [0, 1, 2].map(|k| ((b.pivot[k] - pp[k] + o[k]) * S) as f32)
                }).collect();
                let acc = bin.floats(&v, "VEC3", None, false);
                samplers.push(json!({"input": a_time, "output": acc, "interpolation": "LINEAR"}));
                channels.push(json!({"sampler": samplers.len() - 1, "target": {"node": bi, "path": "translation"}}));
            }
            if has(crate::model::Channel::Scale) {
                let v: Vec<f32> = poses.iter().flat_map(|p| get(p).scale.map(|x| x as f32)).collect();
                let acc = bin.floats(&v, "VEC3", None, false);
                samplers.push(json!({"input": a_time, "output": acc, "interpolation": "LINEAR"}));
                channels.push(json!({"sampler": samplers.len() - 1, "target": {"node": bi, "path": "scale"}}));
            }
        }
        if !channels.is_empty() {
            anims.push(json!({"name": a.name, "channels": channels, "samplers": samplers}));
        }
    }
    bin.align();
    let mut doc = json!({
        "asset": {"version": "2.0", "generator": "blockforge"},
        "scene": 0,
        "scenes": [{"name": m.name, "nodes": roots}],
        "nodes": nodes,
        "meshes": meshes,
        "materials": [material],
        "textures": textures,
        "images": images,
        "samplers": [{"magFilter": 9728, "minFilter": 9728, "wrapS": 33071, "wrapT": 33071}],
        "buffers": [{"byteLength": bin.data.len()}],
        "bufferViews": bin.views,
        "accessors": bin.accessors,
    });
    if !anims.is_empty() {
        doc["animations"] = json!(anims);
    }
    let mut js = serde_json::to_vec(&doc)?;
    while js.len() % 4 != 0 {
        js.push(b' ');
    }
    let total = 12 + 8 + js.len() + 8 + bin.data.len();
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(b"glTF");
    out.extend_from_slice(&2u32.to_le_bytes());
    out.extend_from_slice(&(total as u32).to_le_bytes());
    out.extend_from_slice(&(js.len() as u32).to_le_bytes());
    out.extend_from_slice(b"JSON");
    out.extend_from_slice(&js);
    out.extend_from_slice(&(bin.data.len() as u32).to_le_bytes());
    out.extend_from_slice(b"BIN\0");
    out.extend_from_slice(&bin.data);
    Ok(out)
}

/// OBJ + MTL text (rest pose, world space). The texture is written separately as `<mtl_tex>`.
pub fn to_obj(m: &Model, mtl_name: &str, tex_file: &str) -> (String, String) {
    let mut obj = format!("# blockforge\nmtllib {mtl_name}\n");
    let mut vi = 1;
    for (bi, b) in m.bones.iter().enumerate() {
        obj.push_str(&format!("o {}\nusemtl skin\n", b.name));
        for q in geom::quads(m, &Pose::new()).into_iter().filter(|q| q.bone == bi) {
            let Some(uv) = q.uv else { continue };
            if geom::len(q.n) < 0.5 {
                continue;
            }
            for p in q.p {
                obj.push_str(&format!("v {:.6} {:.6} {:.6}\n", p[0] * S, p[1] * S, p[2] * S));
            }
            for t in uv {
                obj.push_str(&format!("vt {:.6} {:.6}\n", t[0] / m.tex_w.max(1) as f64, 1.0 - t[1] / m.tex_h.max(1) as f64));
            }
            obj.push_str(&format!("vn {:.4} {:.4} {:.4}\n", q.n[0], q.n[1], q.n[2]));
            let n = vi / 4 + 1;
            let tri_n = cross(sub(q.p[1], q.p[0]), sub(q.p[2], q.p[0]));
            let order = if dot(tri_n, q.n) >= 0.0 { [0, 1, 2, 3] } else { [0, 3, 2, 1] };
            obj.push('f');
            for k in order {
                obj.push_str(&format!(" {}/{}/{}", vi + k, vi + k, n));
            }
            obj.push('\n');
            vi += 4;
        }
    }
    let mtl = format!("newmtl skin\nKd 1 1 1\nmap_Kd {tex_file}\nmap_d {tex_file}\nillum 1\n");
    (obj, mtl)
}
