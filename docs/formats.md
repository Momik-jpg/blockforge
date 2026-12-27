# blockforge – File Format Specification

Target: a headless Rust tool that writes GeckoLib-loadable `.geo.json` and `.animation.json` files, and optionally a `.bbmodel` that Blockbench can open, without using Blockbench.

Research date: 2026-12-15. Most statements below come from reading the **source code** that parses these files: the GeckoLib loader and the Blockbench exporter. The source wins over the documentation. Each section lists its sources. Tags used:

- **[SRC]** read directly in source code (URL given)
- **[DOC]** stated in official documentation (URL given)
- **[DERIVED]** my own conclusion from reading [SRC] code; no test was run
- **[UNVERIFIED]** not confirmed by a primary source

Pinned source revisions used:

| Name | Ref | Base URL |
|---|---|---|
| GeckoLib 5 (MC 26.3, `5.5.7`) | branch `26.3` | `https://github.com/bernie-g/geckolib/tree/26.3/common/src/main/java/com/geckolib/` |
| GeckoLib 4 (MC 1.21.1, `4.9.6`) | branch `1.21.1` | `https://github.com/bernie-g/geckolib/tree/1.21.1/common/src/main/java/software/bernie/geckolib/` |
| Blockbench (`5.2.4`) | branch `master` (commit of 2026-11-30) | `https://github.com/JannisX11/blockbench/tree/master/js/` |
| GeckoLib Blockbench plugin (`4.2.5`) | branch `master` | `https://github.com/JannisX11/blockbench-plugins/blob/master/plugins/geckolib/geckolib.js` |
| GeckoLib 5 wiki | `HEAD` | `https://github.com/Tslat/Geckolib-Wiki/tree/HEAD/docs` (rendered at wiki.geckolib.com) |
| Bedrock geometry schema 1.21.0 | – | `https://learn.microsoft.com/en-us/minecraft/creator/reference/content/schemasreference/schemas/minecraftschema_geometry_1.21.0` |
| Bedrock actor animation schema 1.8.0 | – | `https://learn.microsoft.com/en-us/minecraft/creator/reference/content/schemasreference/schemas/minecraftschema_actor_animation_1.8.0` |

Note: the paths in Blockbench moved. `js/io/formats/bedrock.js` and `js/io/formats/bbmodel.js` no longer exist. The files are now `js/formats/bedrock/bedrock.js`, `js/formats/bedrock/bedrock_animation.js` and `js/formats/bbmodel.js` [SRC: repo tree of `JannisX11/blockbench@master`].

Abbreviations: **GL5** = GeckoLib 5.x, **GL4** = GeckoLib 4.x, **BB** = Blockbench.

---

## 0. Versions (as of 2026-12-15)

Source: Modrinth API `https://api.modrinth.com/v2/project/geckolib/version` [SRC], `gradle/libs.versions.toml` / `gradle.properties` of each GeckoLib branch [SRC].

| Minecraft | GeckoLib (latest) | Published | Type |
|---|---|---|---|
| 26.4 | 5.6-alpha-1 (branch `main`) | 2026-12-10 | alpha |
| 26.3 | 5.5.7 | 2026-09-22 | release |
| 26.2 | 5.5.8 | 2026-11-23 | release (newest stable GL5) |
| 26.1 / 26.1.2 | 5.5 / 5.5.3 | 2026-03-24 / 2026-11-23 | release |
| 1.21.11 | 5.4.6 | 2026-11-23 | release |
| 1.21.10 | 5.3-alpha-3 | 2025-10-29 | release |
| 1.21.5 – 1.21.8 | 5.1.0 – 5.2.2 | 2025 | release |
| 1.21.4 / 1.21.3 | 4.8.5 / 4.7.3 | 2025-06-06 | release |
| 1.21.1 | 4.9.6 | 2026-11-30 | release (newest stable GL4) |
| 1.20.1 | 4.8.6 | 2026-11-27 | release |

- GL5 starts at MC 1.21.5. GL4 covers MC 1.20 to 1.21.4 [DOC: wiki.geckolib.com version selector].
- Loaders: NeoForge, Forge and Fabric (all three for 26.x) [SRC: Modrinth API].
- GL5 changed its Java package from `software.bernie.geckolib` to `com.geckolib` in the 26.x branches [SRC: branch `26.3` tree]. The JSON formats are not affected.
- Blockbench `5.2.4` [SRC: `package.json@master`]. GeckoLib plugin `4.2.5`, needs Blockbench `>=5.0.0 <6.0.0` [SRC: `blockbench-plugins/plugins.json`].

---

## 1. Bedrock geometry `.geo.json` (as GeckoLib reads it)

### 1.1 Accepted `format_version`

**GL5** [SRC: `loading/definition/geometry/object/ModelFormatVersion.java`, `loading/loader/GeckoLibGsonLoader.java`]
- Known values: `"1.12.0"`, `"1.14.0"`, `"1.16.0"`, `"1.19.30"`, `"1.21.0"`, `"1.21.20"`. All of them are marked as supported.
- Any other string (for example BB's `"1.21.110"`) only logs the warning `Unknown geo model format version` and still loads.
- The key `format_version` itself is required: `GsonHelper.getAsString(obj, "format_version")` throws if it is missing.

**GL4** (4.9.6) [SRC: `loading/json/FormatVersion.java`, `cache/GeckoLibCache.java`]
- Only `"1.12.0"` loads without a warning.
- `"1.14.0"` and `"1.21.0"` log `Unsupported geometry json version`, but the model still loads.

**BB exporter** [SRC: `js/formats/bedrock/bedrock.js` `getFormatVersion()`] picks the version like this:
- `1.21.110` if display transforms are exported;
- `1.21.0` if any per-face UV has a `rotation`;
- `1.16.0` if any bone has a `binding`;
- `1.12.0` otherwise.

The GeckoLib plugin rewrites `1.14.0`, `1.21.0` and `1.21.20` back to `"1.12.0"` on export [SRC: plugin `onBedrockCompile`].

**Recommendation for blockforge:** always write `"format_version": "1.12.0"`. Both GL4 and GL5 accept it, and GL4/GL5 still read `uv_rotation` under that version (see §2.3).

### 1.2 Structure and fields

```
root
├─ format_version : string                       (required)
├─ debug          : bool                         (optional, ignored)
└─ minecraft:geometry : array<GeometryDefinition> (required, ≥1; GL5 only uses element [0])
   GeometryDefinition
   ├─ description : object  (GL5 tolerates absence with a warning; write it)
   │  ├─ identifier            : string   "geometry.<name>"   (ignored by GL5)
   │  ├─ texture_width         : int      (GL5: defaults to 16 + warning if missing → always write)
   │  ├─ texture_height        : int      (same)
   │  ├─ visible_bounds_width  : float    (optional, not used for rendering)
   │  ├─ visible_bounds_height : float    (optional, not used for rendering)
   │  └─ visible_bounds_offset : [f,f,f]  (optional, not used for rendering)
   ├─ cape  : string (optional, ignored)
   └─ bones : array<Bone> (optional; empty array → empty model)
      Bone
      ├─ name     : string            (required, unique)
      ├─ parent   : string            (optional; must name an existing bone)
      ├─ pivot    : [f,f,f]           (optional, default [0,0,0]) model units, absolute model space
      ├─ rotation : [f,f,f]           (optional, default [0,0,0]) degrees
      ├─ mirror   : bool              (optional; default for cubes of this bone)
      ├─ inflate  : float             (optional; default for cubes of this bone)
      ├─ render_group_id : int        (optional, ignored)
      ├─ binding  : string            (optional, ignored by GL)
      ├─ debug    : bool              (ignored)
      ├─ cubes    : array<Cube>       (optional)
      ├─ locators : map<string, [f,f,f] | {offset:[f,f,f], rotation:[f,f,f]}> (optional)
      ├─ poly_mesh      : object      (parsed, NOT rendered by GL5 – see §4.1)
      └─ texture_meshes : array       (parsed, NOT rendered by GL5)
      Cube
      ├─ origin   : [f,f,f]  (default [0,0,0]) lower (min x/y/z) corner, absolute model space, Bedrock X
      ├─ size     : [f,f,f]  (default [0,0,0]) model units
      ├─ rotation : [f,f,f]  (optional) degrees
      ├─ pivot    : [f,f,f]  (optional) rotation pivot, absolute model space
      ├─ inflate  : float    (optional, overrides bone.inflate)
      ├─ mirror   : bool     (optional, overrides bone.mirror)
      └─ uv       : [u,v]  (box UV)  |  {north|south|east|west|up|down: FaceUV}  (per-face)
      FaceUV
      ├─ uv          : [f,f]  (required)
      ├─ uv_size     : [f,f]  (optional; may be negative = flipped)
      ├─ uv_rotation : int    (optional; 0/90/180/270 clockwise)
      └─ material_instance : string (optional, ignored by GL)
```

Sources:
- GL5 [SRC]: `Geometry.java`, `GeometryDefinition.java`, `GeometryDescription.java`, `GeometryBone.java`, `GeometryCube.java`, `GeometryLocator.java`, `GeometryUv*.java`, `GeometryPolyMesh.java`.
- Bedrock [DOC]: geometry 1.21.0 schema.

Validation rules that GL5 enforces [SRC: `Geometry.java` `validateBoneStructure`]:
- A bone may not name itself as its parent. Otherwise: `IllegalArgumentException`.
- Every `parent` must name an existing bone. Otherwise: `IllegalArgumentException`.
- An empty `minecraft:geometry` array throws `No geometry definitions found in model file!`.
- The JSON is parsed with `Strictness.LENIENT`.

Locator rule [DERIVED from `GeometryLocator.java`]: in the object form, `GsonHelper.getAsJsonArray(obj,"offset")` and `GsonHelper.getAsJsonArray(obj,"rotation")` are called **without defaults**. An object locator therefore needs **both** keys, or parsing fails. The array form `[x,y,z]` is always safe.
- Duplicate locator names log an error [SRC].
- BB may write `ignore_inherited_scale`. GL ignores it.

### 1.3 Units and coordinate system

- **Units.** 1 model unit = 1 pixel = 1/16 block. GL5 divides positions by 16 when it bakes and renders: `JsonUtil.modelToWorldUnits(v) = v / 16` and `poseStack.translate(pivot/16f)` [SRC: `util/JsonUtil.java`, `cache/model/GeoBone.java`].
- **Absolute coordinates.** Bone `pivot` and cube `origin`/`pivot` are in **absolute model space**. They are not relative to the parent bone [DOC: schema calls them "in model space units"]. GL keeps them absolute and only uses the hierarchy for rotation, translation and scale propagation [SRC: `RenderUtil.prepMatrixForBone`].
- **Y up.** Y is up in all three spaces (Bedrock file, BB, GL runtime).
- **X axis flip.** A Bedrock file stores X **negated** relative to Blockbench's editor space (= Java model space = GL runtime space).

The BB exporter converts like this [SRC: `js/formats/bedrock/bedrock.js` `compileCube`, `compileGroup`]:

```
bedrock.cube.origin   = [ -(bb.from.x + size.x), bb.from.y, bb.from.z ]   // i.e. -bb.to.x
bedrock.cube.size     = bb.to - bb.from
bedrock.cube.pivot    = [ -bb.origin.x, bb.origin.y, bb.origin.z ]        // BB cube "origin" = rotation pivot
bedrock.cube.rotation = [ -bb.rot.x, -bb.rot.y, bb.rot.z ]                 // written only if non-zero
bedrock.bone.pivot    = [ -bb.group.origin.x, bb.group.origin.y, bb.group.origin.z ]
bedrock.bone.rotation = [ -bb.group.rot.x, -bb.group.rot.y, bb.group.rot.z ]   // written only if non-zero
locator offset        = [ -pos.x, pos.y, pos.z ], locator rotation = [ -rx, -ry, rz ]
```

GL5 reverses the same flip when it bakes [SRC: `GeometryBone.bake`, `GeometryCube.bake`]:

```
bone.pivot  -> (-x, y, z)
bone.rot    -> radians(-x, -y, z)
cube.origin -> (-(origin.x + size.x), y, z) / 16
cube.pivot  -> (-x, y, z)                          // stays in model units; divided by 16 at render
cube.rot    -> radians(-x, -y, z)
```

GL4 4.9.6 does the same [SRC: `loading/object/BakedModelFactory.java` lines with `-(origin.x + size.x) / 16d`, `Math.toRadians(-rotation.x)`].

**Result:** GL's internal space is identical to Blockbench editor space. blockforge can model everything internally in BB/Java space and apply the `x → -x`, `rot(x,y) → -rot(x,y)` flip only when it writes Bedrock JSON.

### 1.4 Pivot and rotation semantics

- **Bone rotation** is a rest-pose rotation around the bone `pivot`. Units: degrees.
- **Rotation order** [DOC]: "x-then-y-then-z order". GL implements it as `Quaternionf.rotationZYX(z, y, x)` [SRC: `util/RenderUtil.optionalRotateZYX`], i.e. the matrix is `Rz·Ry·Rx`, so a vertex is rotated about X first, then Y, then Z.
- **Per-bone transform order at render time** [SRC: `RenderUtil.prepMatrixForBone`, `animation/state/BoneSnapshot.translate`]:
  1. translate by animated position `(-px, py, pz)/16`
  2. translate to `pivot/16`
  3. rotate ZYX by `(baseRot + animRot)`
  4. scale by animated scale
  5. translate by `-pivot/16`
  6. draw cubes and children
- **Cube rotation** is applied around the cube `pivot`: translate(pivot/16) → rotate ZYX → translate(−pivot/16) [SRC: `cache/model/cuboid/GeoCube.java`].
- **Missing cube pivot — differs from Bedrock.** The Bedrock spec says a missing pivot means the cube center [DOC]. GL5 uses `[0,0,0]` instead [SRC: `GeometryCube.bake`: `this.pivot == null ? Vec3.ZERO`]. **Always write `pivot` when a cube has a `rotation`.** BB always does [SRC: `compileCube`].
- **Cube rotation in BB is single-axis.** BB's Bedrock format allows arbitrary 3-axis cube rotation (`rotate_cubes: true` in the GeckoLib format). Java block models are limited to one axis in 22.5° steps, but that does not apply here [SRC: plugin `ModelFormat` options].
- **Zero-size axes.** If `size.x == 0`, only the faces whose normal lies on the X axis are kept (same for Y and Z). This is used for flat planes [SRC: `GeometryCube.isZeroSizeFace`].
- **Inflate** grows every vertex by `inflate/16` in all directions. UVs are not changed [SRC: `VertexSet`].

### 1.5 Minimal valid example (GL4 + GL5)

```json
{
  "format_version": "1.12.0",
  "minecraft:geometry": [
    {
      "description": {
        "identifier": "geometry.example",
        "texture_width": 64,
        "texture_height": 64,
        "visible_bounds_width": 2,
        "visible_bounds_height": 2,
        "visible_bounds_offset": [0, 1, 0]
      },
      "bones": [
        {
          "name": "root",
          "pivot": [0, 0, 0]
        },
        {
          "name": "body",
          "parent": "root",
          "pivot": [0, 12, 0],
          "rotation": [10, 0, 0],
          "cubes": [
            { "origin": [-4, 8, -2], "size": [8, 8, 4], "uv": [0, 0] },
            {
              "origin": [-1, 16, -1], "size": [2, 2, 2], "pivot": [0, 17, 0], "rotation": [0, 45, 0],
              "uv": {
                "north": { "uv": [24, 0], "uv_size": [2, 2] },
                "south": { "uv": [26, 0], "uv_size": [2, 2] },
                "east":  { "uv": [28, 0], "uv_size": [2, 2] },
                "west":  { "uv": [30, 0], "uv_size": [2, 2] },
                "up":    { "uv": [26, 4], "uv_size": [-2, -2] },
                "down":  { "uv": [28, 4], "uv_size": [-2, -2] }
              }
            }
          ],
          "locators": { "mouth": [0, 18, -1] }
        }
      ]
    }
  ]
}
```

---

## 2. UV layouts

### 2.1 Box UV (`"uv": [u, v]`)

Source: GL5 `loading/definition/geometry/object/GeometryQuadUvs.ofBoxUv` and `GeometryUvPair.bakeQuad` [SRC]. They match BB `js/outliner/types/cube.js` `updateUV` (box-UV `face_list`) [SRC]. GL4 `BakedModelFactory.buildQuad` is the same [SRC].

Let `w = floor(size.x)`, `h = floor(size.y)` and `d = floor(size.z)`. GL **floors** the size for box UV [SRC: `Mth.floor(cubeSize.x)` in `GeometryUvPair`]. Fractional sizes therefore give integer UV rects.

The faces use Bedrock/Minecraft direction names: north = −Z, south = +Z, east = +X, west = −X. Each rect is `[u0, v0, width, height]` in texels:

| Face | U start | V start | Width | Height | Note |
|---|---|---|---|---|---|
| east | `u` | `v + d` | `d` | `h` | |
| north | `u + d` | `v + d` | `w` | `h` | front |
| west | `u + d + w` | `v + d` | `d` | `h` | |
| south | `u + 2d + w` | `v + d` | `w` | `h` | back |
| up | `u + d` | `v` | `w` | `d` | |
| down | `u + d + w` | `v + d` | `w` | `−d` | V-flipped: the rect covers `v … v+d`, sampled bottom-up |

Texture footprint: `(2d + 2w) × (d + h)` texels, starting at `(u, v)`:

```
          u   u+d    u+d+w   u+2d+w  u+2d+2w
 v        +----+------+------+
          |    |  up  | down |
 v+d      +----+------+------+-------+
          |east|north | west | south |
 v+d+h    +----+------+------+-------+
```

Inside a face rect, the quad vertices are assigned so that the image is not mirrored when you look at the face from outside. GL swaps `u` and `u+width` for this unless `mirror` is set [SRC: `GeometryQuadUvs.adjustVerticesForMirrorAndRotation`].

### 2.2 Mirror

`cube.mirror` (or the inherited `bone.mirror`) works like this [SRC: GL5 `VertexSet.verticesForQuad`, `GeometryQuadUvs`; DOC: schema "Mirrors the UV's … along the x axis, also causes the east/west faces to get flipped"]:
- The east and west **geometry** quads are swapped: the east rect is drawn on the west side and the reverse.
- Each face's U range is reversed (the texture is horizontally mirrored).
- The normal's X is negated.
- For per-face UV only, mirror also swaps up and down (`mirror && !boxUv`).

BB writes `mirror` on a cube only when it differs from the bone's: `if (cube.mirror_uv === !bone.mirror) template.mirror = cube.mirror_uv`. BB writes `bone.mirror = true` only in box-UV projects [SRC: `compileCube`, `compileGroup`].

### 2.3 Per-face UV (`"uv": { face: {...} }`)

- Each face is optional. A **missing face is not rendered** [SRC: `GeometryUvMapping.bakeQuad` returns null; DOC].
- `uv` is the start corner in texels. `uv_size` is the extent in texels. The schema says `uv_size` defaults to the box dimensions when missing [DOC].
  - **[DERIVED]** In GL5, `GeometryUvMappingDetails` reads `uv_size` with `GsonHelper.getAsObject(obj,"uv_size", context, …)` **without a default**, so a missing `uv_size` may throw. **Always write `uv_size`.**
- Texture coordinates are normalized by `texture_width` / `texture_height` from the description [SRC].
- **Up/down convention (as BB writes it)** [SRC: `compileCube`]: for `up` and `down`, BB writes `uv = [u2, v2]` and `uv_size = [-(u2-u1), -(v2-v1)]`, where `[u1,v1,u2,v2]` is the BB editor rect. Negative sizes are legal and mean the face is flipped. blockforge should copy this if its output must round-trip through BB.
- **`uv_rotation`** is an int in degrees, applied clockwise in 90° steps. Negative values and values ≥ 360 are normalized [SRC: GL5 `UvFaceRotation.fromDegrees`].
  - The vertex UV assignment is `NONE:{u,v | u2,v | u2,v2 | u,v2}` and rotates by one vertex per step [SRC: `UvFaceRotation.createRotatedUvs`].
  - GL4 4.9.6 parses `uv_rotation` too [SRC: `loading/json/raw/FaceUV.java`].
- GL reads `uv_rotation` whatever the `format_version` is. The plugin forces `1.12.0` even when rotations exist [SRC: plugin `onBedrockCompile`].
- **Box UV and per-face UV can be mixed** per cube in one file. The choice depends only on the JSON type of `uv`: array means box UV, object means per-face [SRC: GL5 `GeometryUv.gsonDeserializer`].

---

## 3. GeckoLib `.animation.json` (Bedrock actor animation)

### 3.1 Structure

```
root
├─ format_version : string   (required key; value not validated by GL5; write "1.8.0")
├─ geckolib_format_version : int   (written by the GL plugin = 2 when bezier is not baked; ignored by GL5 parser) [SRC plugin]
└─ animations : map<string, Animation>   (required; GL5 throws if missing; empty map throws only in dev env)
   Animation
   ├─ loop             : bool | "loop" | "play_once" | "hold_on_last_frame" | "true" | "false"  (optional)
   ├─ animation_length : float seconds (optional)
   ├─ start_delay, loop_delay, anim_time_update, blend_weight : molang string (parsed, NOT used by GL5)
   ├─ override_previous_animation : bool (parsed, NOT used by GL5)
   ├─ bones            : map<boneName, BoneAnim>   (optional)
   ├─ sound_effects    : map<timestamp, {effect, locator?, pre_effect_script?, bind_to_actor?}>
   ├─ particle_effects : map<timestamp, {effect, locator?, pre_effect_script?, bind_to_actor?}>
   └─ timeline         : map<timestamp, string>   (custom instruction keyframes)
   BoneAnim
   ├─ relative_to : object (ignored)
   ├─ position : Channel   (model units, pixels)
   ├─ rotation : Channel   (degrees)
   └─ scale    : Channel   (multiplier)
```

Sources:
- GL5 [SRC]: `loading/definition/animation/ActorAnimations.java`, `ActorAnimation.java`, `ActorBoneAnimation.java`, `ActorBoneAnimationEntry.java`, `ActorBoneAnimationKeyframe.java`, `ActorBoneAnimationKeyframeValues.java`, `ActorAnimationSoundEffect.java`, `ActorAnimationParticleEffect.java`.
- Bedrock [DOC]: actor_animation 1.8.0 schema. BB writes `format_version: "1.8.0"` [SRC: `bedrock_animation.js`].

**Loop mapping (GL5)** [SRC: `ActorAnimation.determineLoopType`, `animation/object/LoopType.java`]:
- absent → `PLAY_ONCE`
- `true` → `LOOP`
- `false` → `PLAY_ONCE`
- a string is looked up by name: `"loop"`, `"true"`, `"play_once"`, `"false"`, `"hold_on_last_frame"`
- an unknown string or `"default"` → `PLAY_ONCE`

BB writes `true`, `"hold_on_last_frame"`, or omits the key [SRC: `bedrock_animation.js` line ~421].

**Length (GL5)** [SRC: `calculateUnknownAnimationLength`]:
- If `animation_length` is absent, the length is the largest keyframe timestamp over all bones.
- If that is 0, the length is `Double.MAX_VALUE` (infinite).
- Sound, particle and timeline timestamps are **not** included in that calculation. Write `animation_length` explicitly.
- GL4 converts the length to ticks (`× 20`) internally [SRC: GL4 `BakedAnimationsAdapter`].

### 3.2 Channel value forms

A channel (`position`/`rotation`/`scale`) can be one of these [SRC: `ActorBoneAnimationEntry.gsonDeserializer`, `ActorBoneAnimationKeyframe`, `ActorBoneAnimationKeyframeValues`]:

| Form | Example | Meaning |
|---|---|---|
| constant number / Molang string | `"rotation": 15` or `"math.sin(query.anim_time*90)*10"` | the same value on x, y and z, constant for the whole animation |
| array of 1 or 3 | `"rotation": [0, "q.anim_time*90", 0]` | constant vector (1 element = uniform). Elements: number or Molang string |
| `{ "vector": [...] , ...}` | `{"vector":[0,0,0]}` | constant vector |
| timestamp map | `{"0.0": [...], "0.5": {...}}` | keyframes; keys are decimal strings in **seconds** |

A keyframe value inside a timestamp map can be:
- `number` / `string` / `[1|3]` — a plain value
- an object with these optional keys:
  - `vector: [3]` — the value
  - `pre: <keyframe>` — the value just before the timestamp (inserted at `t − ε`)
  - `post: <keyframe>` — the value just after the timestamp (inserted at `t + ε`)
  - `lerp_mode: string` — the Bedrock key; GL treats it as the easing name
  - `easing: string` — the GL key; `lerp_mode` wins if both are present
  - `easingArgs: [number|string]` — arguments for parameterized easings (back, elastic, bounce, step)
  - A `pre`/`post` without its own easing inherits the parent's easing [SRC: `inheritParentEasings`].

Other parsing rules:
- Keys that are out of order are re-sorted with a warning. Duplicate timestamps log a warning.
- An empty array or an empty map throws.
- A map with **one** keyframe is forced to linear.
- Easing names are matched **case-insensitively** [SRC: `EasingType.fromString` uses `toLowerCase`]. An unknown name falls back to `linear`.

GL5 easing names [SRC: `animation/object/EasingType.java`]:
- `linear` (alias `none`), `step`, `catmullrom`
- `easeinsine`, `easeoutsine`, `easeinoutsine`
- `easein|out|inoutquad`, `…cubic`, `…quart`, `…quint`, `…expo`, `…circ`
- `…back`, `…elastic`, `…bounce` (these take `easingArgs`)

GL4 4.9.6 has the same set [SRC: GL4 `animation/EasingType.java`].

**Bezier is not a runtime easing.**
- Neither GL4 nor GL5 registers `bezier`, so `"easing": "bezier"` falls back to **linear** [SRC: `EasingType.fromString` default].
- The GL BB plugin either bakes bezier keyframes into many linear keyframes (setting `geckolib_bake_in_bezier_keyframes`), or writes `{"vector":…,"easing":"bezier","left":…,"left_time":…,"right":…,"right_time":…}` and sets `geckolib_format_version: 2` [SRC: plugin `geckolibGetArray`, `buildFile` patch].
- blockforge should **bake bezier into sampled linear keyframes** itself.

**How BB writes keyframes** [SRC: `js/animations/keyframe.js` `compileBedrockKeyframe`]:
- linear, single value: `[x,y,z]`
- catmullrom: `{ "pre"?: [...], "post": [...], "lerp_mode": "catmullrom" }`
- step: the next keyframe becomes `{ "pre": prevValue, "post": value }`
- a keyframe with two data points: `{pre, post}`

The GL plugin instead writes `{ "vector": [...], "easing": "<name>", "easingArgs"?: [...] }` or `{pre, post, easing}` [SRC: plugin `geckolibGetArray`].

### 3.3 Sign conventions

- **Rotation.** JSON values are in **degrees**, in the Bedrock convention. GL5 wraps x and y in `Negative(ToRad(v))` and z in `ToRad(v)` [SRC: `ActorBoneAnimationKeyframe.bakeTriplet`]. This applies to Molang values too.
  - The animated rotation is **added** to the bone's rest rotation [SRC: `RenderUtil.translateAndRotateMatrixForBone`].
  - GL4 4.9.6 negates/converts **constant** rotation values at load: `Math.toRadians(-x)`, `Math.toRadians(-y)`, `Math.toRadians(z)`. Its handling of mutable (Molang) values is not visible in that adapter [UNVERIFIED for GL4 Molang rotation sign] [SRC: GL4 `BakedAnimationsAdapter` lines 205–207].
- **Position.** Pixels, Bedrock convention. GL applies `translate(-x/16, y/16, z/16)` [SRC: `BoneSnapshot.translate`]. The offset is relative to the rest pose and is applied before the pivot and rotation.
- **Scale.** A plain multiplier with no sign flip, applied after rotation, around the pivot. `[1,1,1]` = rest.
- **Converting BB editor values to JSON.** Negate `position.x`, `rotation.x` and `rotation.y`. BB does exactly this on export (`flipArray`) and reverses it on import (`getKeyframeDataPoints`) [SRC: `keyframe.js`, `bedrock_animation.js`]. If blockforge builds its keyframes directly in Bedrock convention, it writes them unchanged.

### 3.4 Molang

- In GL5 every value can be a Molang string [DOC: `docs/concepts/animation/molang.mdx`]:
  - operators: `+ - * / % ^ && || ! < <= > >= == != = ?: () ;`
  - `math.*` functions (trig functions take degrees)
  - `query.*` / `q.*`, for example `query.anim_time`, `query.ground_speed`, `query.head_x_rotation`, `query.head_y_rotation`, `query.is_on_ground`, `query.health`, `query.life_time`, `query.limb_swing`, `query.limb_swing_amount`, `query.is_baby`, `query.is_sneaking`, `query.time_of_day`, `query.yaw_speed` and more
  - user variables (`v.name = …;`)
- GL's Molang "is slightly different to Microsoft's" [DOC]. The math engine is under `loading/math/*` [SRC].
- **Keep expressions to the documented set.** Unknown queries are [UNVERIFIED] (likely a parse error or 0).

### 3.5 Sound, particle and custom-instruction keyframes

| Key | GL5 shape | GL5 uses | Notes |
|---|---|---|---|
| `sound_effects["t"]` | **object** `{ "effect": "modid:sound_id", "locator"?: "name" }` | `effect`, `locator` | `pre_effect_script` and `bind_to_actor` are parsed and ignored |
| `particle_effects["t"]` | **object** `{ "effect": "...", "locator"?: "...", "pre_effect_script"?: "..." }` | `effect`, `locator` | |
| `timeline["t"]` | **string** | the raw string → `CustomInstructionKeyframeData` | delivered to the Java handler as text |

[SRC: `ActorAnimationSoundEffect`, `ActorAnimationParticleEffect`, `ActorAnimation` `timeline` via `jsonObjToPrimitiveMap(..., JsonElement::getAsString)`]

Array values per timestamp are a problem:
- The Bedrock schema allows **arrays** of effects per timestamp [DOC].
- BB writes an array when one timestamp has several effects, and an array of strings for multi-line timeline scripts [SRC: `compileBedrockKeyframe`].
- [DERIVED] GL5 calls `json.getAsJsonObject()` on sound and particle values, and `getAsString()` on timeline values. An array value would therefore throw. A one-element string array might pass `getAsString`, but that is [UNVERIFIED].
- **blockforge: write exactly one object or one string per timestamp.** Put several instructions in one timeline string, separated by `;`.

The effects only fire if the mod registers the matching keyframe handlers on the `AnimationController`. Without them they do nothing [DOC: `docs/miscellaneous/keyframe-markers.mdx` (page exists; contents not reviewed in detail) — UNVERIFIED detail].

### 3.6 Minimal valid example

```json
{
  "format_version": "1.8.0",
  "animations": {
    "animation.example.idle": {
      "loop": true,
      "animation_length": 2.0,
      "bones": {
        "body": {
          "rotation": {
            "0.0": [0, 0, 0],
            "1.0": { "vector": [5, 0, 0], "easing": "easeInOutSine" },
            "2.0": { "vector": [0, 0, 0], "easing": "easeInOutSine" }
          },
          "position": [0, "math.sin(query.anim_time * 180) * 0.5", 0],
          "scale": 1
        }
      },
      "sound_effects": { "1.0": { "effect": "examplemod:entity.example.breathe" } },
      "timeline": { "0.0": "say_hello;" }
    },
    "animation.example.hit": {
      "loop": "hold_on_last_frame",
      "animation_length": 0.5,
      "bones": {
        "body": {
          "rotation": {
            "0.0": { "post": [0, 0, 0], "lerp_mode": "catmullrom" },
            "0.25": { "post": [-20, 0, 0], "lerp_mode": "catmullrom" },
            "0.5": { "pre": [-20, 0, 0], "post": [0, 0, 0] }
          }
        }
      }
    }
  }
}
```

Notes:
- Animation names are free strings. The `animation.<model>.<name>` pattern is Bedrock convention. GL code refers to the full key, for example `RawAnimation.begin().thenLoop("animation.example.idle")` [UNVERIFIED API detail].
- Bones that are in the animation but missing from the model are ignored [UNVERIFIED].

---

## 4. GeckoLib constraints

### 4.1 Meshes

- **Not supported** in GL4 or GL5. Everything is rendered from cubes.
  - GL5 parses `poly_mesh` and `texture_meshes` but documents them as "Not used by GeckoLib" [SRC: `GeometryBone.java`, `GeometryPolyMesh.java`]. `Geometry.bake` builds only `CuboidGeoBone` + `GeoCube` [SRC].
  - GL4 has raw `PolyMesh`/`TextureMesh` classes, but `BakedModelFactory` builds only cube quads [SRC: GL4 `loading/object/BakedModelFactory.java`].
- The GL BB format does **not** turn on `meshes` [SRC: plugin `new ModelFormat(...)` option list], so BB will not even offer mesh elements in a GeckoLib project.
- BB's Bedrock exporter does not write BB mesh elements to the geo (`compileGroup` handles only `Cube`, `Locator`/`NullObject` and `TextureMesh`) [SRC].
- The 5.6-alpha (MC 26.4) was not checked [UNVERIFIED].

### 4.2 Per-face UV

- Supported in GL4 and GL5, including `uv_size` (negative allowed) and `uv_rotation` [SRC: §2.3].
- The GL BB format sets `box_uv: true`, `optional_box_uv: true`, `uv_rotation: true` [SRC: plugin], so box and per-face UV can be mixed per cube.
- `material_instance` is ignored.

### 4.3 Bone naming

- Names must be unique within a model. Children reference parents **by name** [SRC: `Geometry.sortBones`].
- GL5 has no character restriction in the parser [SRC].
- BB matches animation bone names to groups **case-insensitively** on import [SRC: `bedrock_animation.js` `toLowerCase`]. GL's lookup is likely case-sensitive [UNVERIFIED].
- **Recommendation:** use `[a-z0-9_]` names and the exact same spelling in model and animation files.

Special bone names:

| Use | Bone names | Source |
|---|---|---|
| Armor (GL4 and GL5 `GeoArmorRenderer`) | `armorHead`, `armorBody`, `armorRightArm`, `armorLeftArm`, `armorRightLeg`, `armorLeftLeg`, `armorRightBoot`, `armorLeftBoot` | [SRC: GL5 `renderer/GeoArmorRenderer.java` lines 98–105; GL4 `renderer/GeoArmorRenderer.java`] |
| Armor template helper bones (plugin) | `bipedHead`, `bipedBody`, `bipedLeftArm`, `bipedRightArm`, `bipedLeftLeg`, `bipedRightLeg`; parent bones; an `armor*` bone sits inside each. Also `dontTouch` | [SRC: plugin bundled `armorTemplate.json`] |
| Entity head-turning (`DefaultedEntityGeoModel` with head-turning enabled) | `head` | [SRC: GL5 `model/DefaultedEntityGeoModel.java` doc comment] |
| Items / blocks | none required; held-item or block layer bone names are chosen in mod code | [UNVERIFIED as exhaustive] |

### 4.4 File placement

**GL5 (MC 1.21.5+)** [DOC: wiki `docs/updating/important/asset-paths.mdx`, `docs/making-models/placing-the-files.mdx`; SRC: `cache/GeckoLibResources.java` `MODELS_PATH = "geckolib/models"`, `ANIMATIONS_PATH = "geckolib/animations"`]:

```
assets/<modid>/geckolib/models/<subpath>/<name>.geo.json
assets/<modid>/geckolib/animations/<subpath>/<name>.animation.json
assets/<modid>/textures/<subpath>/<name>.png
```

- All `.json` files under those roots are loaded, subfolders included.
- The resource id is the path with the prefix `geckolib/(models|animations)/` and the suffix `.geo.json` / `.animation(s).json` / `.json` removed. Example: `geckolib/models/entity/goat.geo.json` → `<modid>:entity/goat` [SRC: `SUFFIX_STRIPPER`, `PREFIX_STRIPPER`].
- `.geo` / `.animation` in the file name are optional [DOC].
- A `.animation.json` in `models/` or a `.geo.json` in `animations/` throws [SRC: `GeckoLibGsonLoader`].
- Two files that resolve to the same id log a duplicate error [SRC].
- `DefaultedEntityGeoModel(id("goat"))` resolves to `entity/goat` for model and animation, and `textures/entity/goat.png` for the texture. Block, Item and Armor variants use their own subtype folder [SRC: `model/DefaultedGeoModel.java`, `DefaultedEntityGeoModel.subtype() = "entity"`].

**GL4 (≤ MC 1.21.4)** [SRC: GL4 `cache/GeckoLibCache.java` `loadResources(..., "geo", ...)`, `"animations"`]:

```
assets/<modid>/geo/<subpath>/<name>.geo.json
assets/<modid>/animations/<subpath>/<name>.animation.json
assets/<modid>/textures/<subpath>/<name>.png
```

- In GL4 the id keeps the full path, for example `<modid>:geo/entity/goat.geo.json`.
- GL4 skips the namespaces `moreplayermodels`, `customnpcs` and `gunsrpg` [SRC].

**blockforge** should take a `--target gl4|gl5` switch that picks the folder layout. The JSON content can be the same for both.

---

## 5. Blockbench `.bbmodel` essentials

Sources:
- [SRC] `js/formats/bbmodel.js` (`FORMATV = '5.0'`, `compile`, `parse`, `processCompatibility`)
- [SRC] `js/outliner/outliner.js` (`toJSON`, `loadJSON`)
- [SRC] `js/outliner/types/cube.js` (`getSaveCopy`, properties)
- [SRC] `js/outliner/types/group.js`
- [SRC] `js/outliner/abstract/face.ts`
- [SRC] `js/texturing/textures.js`
- [SRC] `js/animations/animation.js`, `timeline_animators.js`, `keyframe.js`
- [SRC] plugin `geckolib.js`

### 5.1 Header

```json
"meta": { "format_version": "5.0", "model_format": "geckolib_model", "box_uv": true }
```

- `meta.format_version`: the current writer uses `"5.0"`. A file with a **newer** version than the running BB shows an error and is not loaded.
- **`model_format` must be `"geckolib_model"`** for the current GeckoLib plugin (`GECKOLIB_MODEL_ID = "geckolib_model"`) [SRC: plugin constants].
  - The id `"animated_entity_model"` from the task brief does **not** appear anywhere in plugin 4.2.5 [SRC: grep].
  - An unknown `model_format` opens a dialog that offers to install a matching plugin, then falls back to the `free` format [SRC: `bbmodel.js` `parse`].
  - Without the GeckoLib plugin installed, `geckolib_model` files show the "invalid format" dialog [DOC: wiki `docs/setup/blockbench/common-issues.mdx`].
  - Whether `animated_entity_model` was the legacy (GL3-era) id is [UNVERIFIED].
- `meta.box_uv` is the project default. Each cube also carries its own `box_uv`.

**Version-dependent animation sign.** When BB loads a file with `meta.format_version < "5.0"`, it **negates** `position.x`, `rotation.x` and `rotation.y` of all bone keyframes, including bezier handle values [SRC: `bbmodel.js` `processCompatibility`]. So:
- With `"5.0"`, keyframes are stored in BB editor space, which equals Bedrock JSON with x (and rotation y) negated.
- Older files are converted on load.
- blockforge writes `"5.0"` and stores editor-space values.

### 5.2 Root fields that blockforge needs

| Field | Type | Notes |
|---|---|---|
| `meta` | object | see above |
| `name` | string | project name (`ModelProject` property) |
| `model_identifier` | string | used as `geometry.<id>` on export and as the default file name `<id>.geo.json` / `<id>.animation.json` [SRC: `bedrock.js` compile; plugin export patch] |
| `geckolib_modid` | string | plugin project property [SRC: plugin `PROPERTY_MODID`] |
| `geckolib_model_type` | string | `"Entity"`, `"Block"`, `"Item"`, `"Armor"`, `"Object"` [SRC: plugin `GeckoModelType`]. Exact serialized form is [UNVERIFIED]; the property type is `"object"` |
| `visible_box` | [w,h,y] | optional |
| `resolution` | `{width:int, height:int}` | becomes `texture_width/height` on geo export |
| `elements` | array<Element> | cubes, locators … |
| `groups` | array<Group> | format 5.0: flat list of groups (bones) |
| `outliner` | array<string \| {uuid, isOpen, children}> | the tree. A string = element uuid; an object = group reference |
| `textures` | array<Texture> | |
| `animations` | array<Animation> | optional |

Legacy `outliner` entries that carry a full group (`name`, `origin`, `rotation`, …) are still accepted ("Legacy group support") [SRC: `Outliner.loadJSON`]. Writing `groups` + uuid references is the current form.

### 5.3 Element (cube)

Values are in BB editor space: X **not** flipped, units are pixels, positions are absolute. The rest-pose coordinates match the Java/GL internal space (§1.3).

```json
{
  "uuid": "6c1f8e2a-0000-4000-8000-000000000001",
  "type": "cube",
  "name": "body",
  "box_uv": true,
  "rescale": false,
  "locked": false,
  "render_order": "default",
  "from": [-4, 8, -2],
  "to": [4, 16, 2],
  "autouv": 0,
  "color": 0,
  "origin": [0, 12, 0],
  "rotation": [0, 0, 0],
  "inflate": 0,
  "mirror_uv": false,
  "uv_offset": [0, 0],
  "faces": {
    "north": { "uv": [4, 4, 12, 12], "texture": 0 },
    "east":  { "uv": [0, 4, 4, 12], "texture": 0 },
    "south": { "uv": [16, 4, 24, 12], "texture": 0 },
    "west":  { "uv": [12, 4, 16, 12], "texture": 0 },
    "up":    { "uv": [12, 4, 4, 0], "texture": 0 },
    "down":  { "uv": [20, 0, 12, 4], "texture": 0 }
  }
}
```

- `origin` here is the cube's **rotation pivot**.
- `rotation` is in degrees, in editor space.
- In a saved `.bbmodel`, `faces.*.texture` is the **index** into `textures`, or `null` for no texture. Internally BB uses the uuid [SRC: `face.ts` `getSaveCopy` with flag `compiling_bbmodel`].
- `faces.*.uv` = `[u1, v1, u2, v2]`. With box UV, BB recomputes the face UVs from `uv_offset` + size, so the face UVs are informative only [SRC: `cube.js` `updateUV`].
- Optional face keys: `rotation` (0/90/180/270), `material_name`, `enabled`.
- Fields that are absent get their defaults.
- `uuid` values must be UUID-format strings. BB checks `isUUID` for keyframes, and groups/elements are looked up by uuid [SRC].

Locator element: `{"uuid":…, "type":"locator", "name":"mouth", "position":[x,y,z], "rotation":[0,0,0]}` [SRC: `locator.js` properties].

### 5.4 Group (bone)

```json
{ "uuid": "6c1f8e2a-0000-4000-8000-0000000000a1", "name": "body",
  "origin": [0, 12, 0], "rotation": [0, 0, 0], "color": 0,
  "export": true, "mirror_uv": false, "isOpen": true, "locked": false, "visibility": true, "autouv": 0 }
```

- `origin` = bone pivot in editor space. Bedrock `pivot.x = -origin.x`.
- `rotation` is in editor space. Bedrock writes `[-x, -y, z]`.
- The parent/child relation comes **only** from `outliner` nesting [SRC: `Outliner.toJSON`/`loadJSON`; `group.js` `getSaveCopy(false)`].

### 5.5 Texture

```json
{ "uuid": "…", "name": "example.png", "folder": "", "namespace": "", "id": "0",
  "width": 64, "height": 64, "uv_width": 64, "uv_height": 64,
  "particle": false, "render_mode": "default", "render_sides": "auto",
  "source": "data:image/png;base64,iVBORw0KGgo…", "internal": true }
```

- Embed the PNG as a data URL in `source`, with `internal: true`.
- Alternatively give `path` (absolute) or `relative_path` (relative to the `.bbmodel`). On load, BB tries `relative_path`, then `path`, then a `source` data URL [SRC: `bbmodel.js` `parse`].
- The GL format is `single_texture: true` [SRC: plugin].

### 5.6 Animation (inside `.bbmodel`)

```json
{
  "uuid": "…", "name": "animation.example.idle",
  "loop": "loop", "override": false, "length": 2, "snapping": 24, "selected": false,
  "anim_time_update": "", "blend_weight": "", "start_delay": "", "loop_delay": "",
  "animators": {
    "<group uuid>": {
      "name": "body", "type": "bone",
      "keyframes": [
        { "uuid": "…", "channel": "rotation", "time": 0, "color": -1,
          "interpolation": "linear", "data_points": [ { "x": "0", "y": "0", "z": "0" } ] },
        { "uuid": "…", "channel": "rotation", "time": 1, "color": -1,
          "interpolation": "linear", "data_points": [ { "x": "-5", "y": "0", "z": "0" } ] }
      ]
    }
  }
}
```

- `loop` ∈ `"once" | "loop" | "hold"` (BB-internal names). The Bedrock export maps them to `false`/absent, `true` and `"hold_on_last_frame"` [SRC: `animation.js`, `bedrock_animation.js`].
- Keyframe `channel` ∈ `position | rotation | scale` for bone animators. Effects go in the animator key `"effects"` with channels `sound | particle | timeline` [SRC: `keyframe.js`, `animation.js`].
- `interpolation` ∈ `linear | catmullrom | step | bezier`. Bezier keyframes also carry `bezier_linked`, `bezier_left_time`, `bezier_left_value`, `bezier_right_time` and `bezier_right_value` [SRC: `keyframe.js` properties].
- `data_points` values are Molang strings or numbers.
  - Stored in **editor space**. Example: a Bedrock rotation of `[5,0,0]` is stored as `x:"-5"`.
  - Two data points = pre/post (a discontinuous keyframe).
- The GL plugin adds per-keyframe `easing` and `easingArgs` [SRC: plugin `geckolibGetArray`/keyframe patches]. How these keys are serialized inside the `.bbmodel` is [UNVERIFIED].
- Effect data points: `{effect, locator, script, file, bind_to_actor}` [SRC: `keyframe.js`].

### 5.7 Minimal `.bbmodel` Blockbench can open

```json
{
  "meta": { "format_version": "5.0", "model_format": "geckolib_model", "box_uv": true },
  "name": "example",
  "model_identifier": "example",
  "geckolib_modid": "examplemod",
  "visible_box": [2, 2, 1],
  "resolution": { "width": 64, "height": 64 },
  "elements": [
    { "uuid": "11111111-1111-4111-8111-111111111111", "type": "cube", "name": "body",
      "box_uv": true, "from": [-4, 8, -2], "to": [4, 16, 2], "origin": [0, 12, 0],
      "uv_offset": [0, 0], "autouv": 0, "color": 0,
      "faces": {
        "north": { "uv": [4, 4, 12, 12], "texture": 0 }, "east": { "uv": [0, 4, 4, 12], "texture": 0 },
        "south": { "uv": [16, 4, 24, 12], "texture": 0 }, "west": { "uv": [12, 4, 16, 12], "texture": 0 },
        "up": { "uv": [12, 4, 4, 0], "texture": 0 }, "down": { "uv": [20, 0, 12, 4], "texture": 0 } } }
  ],
  "groups": [
    { "uuid": "22222222-2222-4222-8222-222222222222", "name": "root", "origin": [0, 0, 0], "rotation": [0, 0, 0] },
    { "uuid": "33333333-3333-4333-8333-333333333333", "name": "body", "origin": [0, 12, 0], "rotation": [0, 0, 0] }
  ],
  "outliner": [
    { "uuid": "22222222-2222-4222-8222-222222222222", "isOpen": true, "children": [
      { "uuid": "33333333-3333-4333-8333-333333333333", "isOpen": true,
        "children": [ "11111111-1111-4111-8111-111111111111" ] } ] }
  ],
  "textures": [
    { "uuid": "44444444-4444-4444-8444-444444444444", "name": "example.png", "id": "0",
      "width": 64, "height": 64, "uv_width": 64, "uv_height": 64,
      "source": "data:image/png;base64,<PNG BASE64>", "internal": true }
  ],
  "animations": []
}
```

The structure follows the BB 5.0 writer/reader [SRC]. **[UNVERIFIED]:** this exact minimal file has not been opened in BB 5.2.4. Before relying on it, load it once in Blockbench with the GeckoLib plugin installed.

---

## 6. Open questions / unverified items

1. **GL5 per-face `uv_size` missing.** It may throw. This is read from the code ([DERIVED]) and was not tested. Mitigation: always write it.
2. **GL5 arrays per timestamp.** Arrays in `sound_effects`, `particle_effects` and `timeline` per timestamp are probably rejected ([DERIVED]). Mitigation: write a single object or string.
3. **GL4 Molang rotation sign.** The GL4 adapter negates only constants. The runtime handling of Molang rotation values in GL4 was not checked.
4. **Legacy `animated_entity_model` id.** Not present in plugin 4.2.5. Its legacy status is unconfirmed.
5. **Plugin-specific `.bbmodel` keys.** The serialization of `geckolib_model_type` and of keyframe `easing`/`easingArgs` was not traced in full.
6. **`.bbmodel` in a real Blockbench.** Done with 5.2.4: a 322-cube model with 7 clips opens and every sampled pose matches blockforge. `bedrock` opens without a plugin; `geckolib_model` shows a dialog when the plugin is missing. Blockbench rounds key times to 1/`snapping` s when it exports, so blockforge writes a `snapping` that fits the keys.
7. **GL 5.6-alpha (MC 26.4, branch `main`).** Not checked for format changes. All GL5 facts above are from branch `26.3` (5.5.7).
8. **Case sensitivity of bone-name lookup** in GL5 animations, and behaviour for animation bones missing from the model.
9. **Context7** was not used. All facts come from primary sources (GitHub source, the Microsoft Learn schema, the GeckoLib wiki source).
