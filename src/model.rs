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
    pub animations: Vec<Animation>,
    pub look: Look,
}

pub type Rgb = [u8; 3];

/// Cube faces in editor space. Index order is used for `FacePaint`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Face {
    /// +x = the mob's right side (Bedrock "east" box-UV rect)
    PosX,
    NegX,
    PosY,
    NegY,
    PosZ,
    /// -z = front ("north")
    NegZ,
}

impl Face {
    pub const ALL: [Face; 6] = [Face::PosX, Face::NegX, Face::PosY, Face::NegY, Face::PosZ, Face::NegZ];
    pub fn index(self) -> usize {
        self as usize
    }
}

/// Colours per face; `None` falls back to the cube colour, then the bone colour, then the palette.
pub type FacePaint = [Option<Rgb>; 6];

/// A rectangle painted onto one face: `rect` = [u, v, w, h] in model pixels, measured on the face
/// as seen from outside, from its top-left corner.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub bone: String,
    pub cube: String,
    pub face: Face,
    pub rect: [f64; 4],
    pub color: Rgb,
    pub glow: bool,
}

/// Everything about the texture: colours from the `.bf`, style, or an existing PNG.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Look {
    pub bone_colors: std::collections::HashMap<String, Rgb>,
    /// (bone, cube) -> per-face colours
    pub cube_paint: std::collections::HashMap<(String, String), FacePaint>,
    /// (bone, cube) -> faces that glow (written to `<model>_glowmask.png`, drawn unshaded)
    pub cube_glow: std::collections::HashMap<(String, String), [bool; 6]>,
    /// 0..1, pixel noise like Minecraft textures
    pub noise: f64,
    /// 0..1, darker 1-texel border on every face
    pub edge: f64,
    /// small painted details on faces (eyes, stripes, inner ears …), applied after the face colours
    pub marks: Vec<Mark>,
    /// degrees: shadows shift towards blue-violet, lights towards yellow (pixel-art hue shifting)
    pub hue: f64,
    /// 0..1, vertical fur strands
    pub fur: f64,
    /// 0..1, side faces lighter at the top and darker at the bottom, tops lighter, bottoms darker
    pub shade: f64,
    /// texture pixels per UV unit (UMR "HD density 2" = 2); 0 or 1 = normal
    pub density: u32,
    /// Existing PNG to use instead of generating one (path as written in the `.bf`).
    pub file: Option<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopMode {
    Loop,
    Once,
    Hold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Channel {
    Rotation,
    Position,
    Scale,
}

impl Channel {
    pub fn json_key(self) -> &'static str {
        match self {
            Channel::Rotation => "rotation",
            Channel::Position => "position",
            Channel::Scale => "scale",
        }
    }
}

/// One keyframe in editor space (rotation in degrees, position in pixels, scale as factor).
#[derive(Clone, Debug, PartialEq)]
pub struct Key {
    pub time: f64,
    pub value: Vec3,
    /// Easing of the transition *into* this keyframe (GeckoLib semantics).
    pub ease: String,
    pub line: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Track {
    pub bone: String,
    pub channel: Channel,
    /// Sorted by time.
    pub keys: Vec<Key>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Animation {
    /// Short name as written in the `.bf`; the JSON key is `animation.<model>.<name>`.
    pub name: String,
    pub length: f64,
    pub loop_mode: LoopMode,
    pub tracks: Vec<Track>,
    /// (time, sound id) – needs a keyframe handler in the mod.
    pub sounds: Vec<(f64, String)>,
    /// (time, instruction text) – GeckoLib custom instruction keyframes.
    pub events: Vec<(f64, String)>,
    /// Full JSON key if it is not `animation.<model>.<name>` (kept on import so mod code still finds it)
    pub json_key: Option<String>,
    pub line: Option<usize>,
}

impl Animation {
    pub fn key(&self, model: &str) -> String {
        self.json_key.clone().unwrap_or_else(|| format!("animation.{model}.{}", self.name))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Bone {
    pub name: String,
    pub parent: Option<String>,
    pub pivot: Vec3,
    pub rotation: Vec3,
    pub cubes: Vec<Cube>,
    /// Named points for particles, held items etc. (editor space)
    pub locators: Vec<Locator>,
    /// Source line in the `.bf` file, if known.
    pub line: Option<usize>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Locator {
    pub name: String,
    pub offset: Vec3,
    pub rotation: Option<Vec3>,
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
    /// Per-face UV exactly as in the Bedrock file. Faces that are missing are not drawn.
    PerFace(Vec<FaceUv>),
}

/// One face of a per-face UV cube, in Bedrock terms (kept 1:1 so export round-trips).
#[derive(Clone, Debug, PartialEq)]
pub struct FaceUv {
    /// north, south, east, west, up, down
    pub name: String,
    pub uv: [f64; 2],
    /// may be negative (flipped)
    pub size: [f64; 2],
    /// 0, 90, 180, 270
    pub rotation: i64,
}

impl FaceUv {
    /// Editor face for a Bedrock face name (east = +x like box UV, see texture.rs).
    pub fn face(&self) -> Option<Face> {
        Some(match self.name.as_str() {
            "east" => Face::PosX,
            "west" => Face::NegX,
            "up" => Face::PosY,
            "down" => Face::NegY,
            "south" => Face::PosZ,
            "north" => Face::NegZ,
            _ => return None,
        })
    }
}

pub const BEDROCK_FACES: [&str; 6] = ["north", "east", "south", "west", "up", "down"];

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
