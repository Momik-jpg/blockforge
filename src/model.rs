//! Internal model in Blockbench editor space (= Java model space = GeckoLib runtime space).
//! Units are pixels (1 block = 16). Y points up.
//! The X flip into Bedrock file space happens only in `export::geo`.

pub type Vec3 = [f64; 3];

#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub name: String,
    pub tex_w: u32,
    pub tex_h: u32,
    pub bones: Vec<Bone>,
    /// Set when an imported file contains a `poly_mesh`; GeckoLib does not render meshes.
    pub has_mesh: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bone {
    pub name: String,
    pub parent: Option<String>,
    pub pivot: Vec3,
    pub rotation: Vec3,
    pub cubes: Vec<Cube>,
    /// Source line in the `.bf` file, if known.
    pub line: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cube {
    pub name: String,
    /// Minimum corner.
    pub from: Vec3,
    pub size: Vec3,
    /// Rotation pivot; only meaningful when `rotation` is non-zero.
    pub pivot: Option<Vec3>,
    pub rotation: Vec3,
    pub inflate: f64,
    pub mirror: bool,
    pub uv: Uv,
    pub line: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Uv {
    /// Not assigned yet; filled by `uv::assign`.
    Auto,
    /// Box UV at the given texel offset.
    Box([f64; 2]),
    /// Shares the box UV of another cube (bone name, cube name), e.g. a mirrored limb.
    SharedWith(String, String),
    /// Per-face UV from an imported file; blockforge does not edit it.
    PerFace,
}

impl Cube {
    pub fn to(&self) -> Vec3 {
        [
            self.from[0] + self.size[0],
            self.from[1] + self.size[1],
            self.from[2] + self.size[2],
        ]
    }

    pub fn is_rotated(&self) -> bool {
        self.rotation.iter().any(|v| *v != 0.0)
    }

    /// True if `p` lies inside the box grown by `tol` on every side (edges count as inside).
    pub fn contains(&self, p: Vec3, tol: f64) -> bool {
        let to = self.to();
        (0..3).all(|a| p[a] >= self.from[a] - tol && p[a] <= to[a] + tol)
    }

    /// Box-UV footprint in texels: (2d + 2w) x (d + h), sizes floored like GeckoLib does.
    pub fn box_uv_footprint(&self) -> (u32, u32) {
        let w = self.size[0].floor().max(0.0) as u32;
        let h = self.size[1].floor().max(0.0) as u32;
        let d = self.size[2].floor().max(0.0) as u32;
        (2 * d + 2 * w, d + h)
    }
}

impl Model {
    pub fn bone(&self, name: &str) -> Option<&Bone> {
        self.bones.iter().find(|b| b.name == name)
    }

    pub fn bone_index(&self, name: &str) -> Option<usize> {
        self.bones.iter().position(|b| b.name == name)
    }

    /// Ancestors of a bone, nearest first. Stops on missing parents or cycles.
    pub fn ancestors(&self, name: &str) -> Vec<String> {
        let mut out = Vec::new();
        let mut cur = self.bone(name).and_then(|b| b.parent.clone());
        while let Some(p) = cur {
            if p == name || out.contains(&p) {
                break;
            }
            out.push(p.clone());
            cur = self.bone(&p).and_then(|b| b.parent.clone());
        }
        out
    }

    pub fn children(&self, name: &str) -> Vec<&Bone> {
        self.bones
            .iter()
            .filter(|b| b.parent.as_deref() == Some(name))
            .collect()
    }
}
