# blockforge – Hinweise für KI-Assistenten

Gilt für alle KI-Werkzeuge (Claude Code, Codex, Cursor, Gemini u. a.). `CLAUDE.md` bindet diese Datei nur ein.

Rust-CLI, die GeckoLib-Modelle (Minecraft) aus `.bf`-Textdateien baut. Lizenz: PolyForm Noncommercial, Urheber Andrin Maag (Momik). Öffentlich: https://github.com/Momik-jpg/blockforge

## Befehle

- Cargo: `$env:USERPROFILE\.cargo\bin\cargo.exe` (Toolchain `x86_64-pc-windows-gnu`); unter Linux/Cloud einfach `cargo`. Windows-exe von Linux aus: `cargo build --release --target x86_64-pc-windows-gnu --target-dir target/dist` (braucht `gcc-mingw-w64-x86-64`)
- Tests: `cargo test --quiet` (alle müssen grün sein)
- Bauen: `cargo build` → `target\debug\blockforge.exe`
- Ein laufendes `serve` sperrt die debug-exe: vorher `Get-Process blockforge | Where Path -like '*\target\debug\*' | Stop-Process`
- Die release-exe ist gesperrt, solange der blockforge-MCP-Server läuft; für Releases `cargo build --release --target-dir target\dist`
- Modell prüfen: `blockforge check <datei>.bf --profile umr` (Ziel: 0 Fehler, 0 Warnungen)
- Ansehen: `blockforge render <datei>.bf --view front|side|top|iso [--anim <name> --time <s>]`, live: `blockforge serve <datei>.bf --port 8766`
- Gezielt ansehen: `--focus <bone>` (Nahansicht, z. B. Gesicht), `--anim <name> --frames 6` (Filmstreifen), `--compare <alt>.bf` (vorher/nachher mit derselben Kamera)

## Arbeitsablauf beim Modellieren

1. Mit einer Vorlage starten: `blockforge new <vorlage> <name>` (MCP: `template`).
2. Nach jeder Änderung `check`: Jede Meldung nennt Code, Zeile und Abhilfe, vertippte Namen bekommen einen Vorschlag.
3. Ansehen: zuerst das Blatt, dann gezielt `--focus` für Details, `--frames` für Animationen, `--compare` gegen die letzte Fassung (alte Fassung vorher sichern, z. B. mit `git show HEAD:<datei> > alt.bf`).
4. Erst bauen, wenn `check --profile umr` 0 Fehler und 0 Warnungen meldet.

Über MCP (`blockforge mcp --root <ordner>`) gibt es dieselben Schritte als Werkzeuge: `syntax` (mit `topic` nur ein Kapitel), `template`, `check`, `info`, `preview`, `build`, dazu `spec` und `werkstatt` für alle weiteren Befehle (siehe unten).

## Koordinaten

Blockbench-Editorraum: Pixel, Y oben, vorne = -z, rechte Seite des Mobs = +x. Seitennamen in `.bf`: `top bottom front back +x -x`. Kommentar = `#` gefolgt von Leerzeichen.

## Modell- und Texturregeln (aus research_notes/Mob-Modelle und Texturen)

- Augen ohne dunklen Ring: Lidlinie oben, Schlitzpupille zur Nase, Glanzpunkt bei beiden Augen auf derselben Seite.
- Kindwürfel ragen 1 px in den Eltern-Würfel, damit an Gelenken keine Keile aufgehen.
- `style hue` klein halten (≈ 8), `fur` ≈ 0.5: sonst wirkt das Fell wie Feuer oder Holzmaserung.
- Jede Änderung mit `check` und mehreren `render`-Ansichten prüfen, Ingame-Test über das UMR-Worktree-QA-Skript.

## UMR-Test

Worktree `C:\Users\Andrin\Desktop\Projekte\UMR\slime\.worktrees\blockforge-test` (Branch `test/blockforge-test-mob`):
`blockforge build <mob>.bf --assets <worktree>\src\main\resources --modid usless_mobs`, dann
`.\tools\visual_qa\run-blockbench-mob-qa.ps1 -Mob <id> -Actions 'attack,hurt'` (Screenshots in `run\screenshots`).

## Werkstatt: alle Blockbench-Aufgaben per Befehl (English, for every agent)

### First steps

1. `blockforge spec` prints a short core text and a list of chapters. Then read only the chapter you need:
   `spec modell` (creatures, items), `spec werkstatt` (all commands), `spec bau` (buildings), `spec terrain`,
   `spec schleifen` (loops, parts), `spec addon`, `spec netz` (glTF to cubes). `spec alles` prints everything.
2. Prefer the MCP server when your client supports MCP: `blockforge mcp --root <project folder>`.
   Tools: `syntax`, `check`, `info`, `preview` (returns a PNG), `build`, `spec`,
   `werkstatt` (runs any command below; prefer `steps`: several command lines in one call, stops at the
   first failure, returns up to four images).
3. Without MCP, call the CLI. Every command prints what it wrote; exit code 1 means errors.
   Chain steps with `blockforge batch -c "check m.bf" -c "render m.bf -o a.png"`.

### Coordinate system

Model pixels (16 = one block), Y up, the model's front faces -Z, the mob's right side is +X.
Rotations in degrees, Blockbench convention, applied Z·Y·X around the pivot.

### Inputs every command accepts

`.bf` (blockforge text), `.geo.json` (+ `.animation.json`, texture, `_glowmask.png` found next to
it or in the GeckoLib asset tree), Blockbench `.bbmodel` (any format; embedded textures and
animations are read), Java Edition block/item `.json` (parents and textures resolved inside an
`assets/` tree).

### Commands

| Goal | Command |
|---|---|
| Write a model | `.bf` file, then `check`, `build` |
| Building, dungeon, ruin | `.bau` file (`new haus`, `new turm`, `new insel`), then `bau check`, `bau render`, `bau build -o x.nbt`, `bau pack` for world generation |
| Landscape, heightmap | `terrain alpine --size 128x90x128 -o t.nbt --render t.png` (`.png`/`.r16` = 16-bit heights) |
| Mesh to Minecraft | `mesh s.glb --height 32 --cell 2 --colors 8` (cubes), `mesh s.glb --blocks s.nbt` (blocks) |
| Look at it | `render m --view sheet --aa 2`, `--cam yaw,pitch --zoom 3 --center x,y,z`, `--turntable 8`, `--anim walk --time .25` |
| Texture | `paint m --repack 10 --mat "*=pelt" --mat "*horn*=bone" --mat "head.eye*=eye"`; relief materials with their own light: steel gold bronze hide pelt timber rock ashlar velvet crystal bone mail jelly (options `:glatt :rand :lamellen :gravur :rand#d9a441`); flat patterns: `paint --list x`; `--ao .5`, `bake-ao`, `repack`, `tex --hue 120` |
| Edit | `edit m --move/--scale/--rename a=b/--delete bone/--parent bone=p/--rotate bone=x,y,z/--ground` |
| Clean up | `optimize m` (hidden cubes and faces, safe for animated bones) |
| Combine parts | `merge base.geo.json part.bf --cut x0,y0,z0,x1,y1,z1 -o dir --name n` |
| Animate | `anim gen m --clip walk`, `anim mirror m --clip walk --offset .5`, `anim bake`, `anim speed`, `anim simplify --tol .25` (fewer keys, same motion). Kinds for `gen`: walk, idle, fly, attack, roar, hurt, death |
| Check animations | `check m --summary`: loop seams (`anim-loop`), single-frame leaps (`anim-jump`), clipping, gaps, feet below ground; one line per clip |
| Walk without sliding feet | `anim walk m --length 1 --amp 1` (knees solved, prints the matching speed in blocks/s) |
| Armour, crown on a figure | `new ruestung x` or `new krone x`, edit, then `addon run minecraft/ruestung in=x.bf name=x out=fertig` |
| Fix feet in the ground | `anim ground m [--clip walk] [--body]` |
| Find slits | `check m --slits` |
| Hitbox, attack reach, VoxelShape | `hitbox m [--boxes 6]` |
| Inventory icon, flat item | `icon m --size 32`, `sprite sword.png --length 32 --thick .8` |
| Project rules and recipes | `addon list`, `check m --profile umr/mob`, `addon run umr/mob in=m.bf`, `tex m --ramp minecraft/glut` |
| Open in Blockbench | `bbmodel m` (GeckoLib plugin) or `bbmodel m --format bedrock` (no plugin; easings are baked into keys) |
| Match a reference image | `compare m sheet.png --view front@x,y,w,h --view left@…` (IoU + diff image) |
| Start from images | `carve front=a.png side=b.png top=c.png:rot180 --height 32` |
| Ship | `pack m --assets <resources> --modid <id> --id <mob>`, `java m --assets … --modid …` |
| Convert | `convert in out.(geo.json|bbmodel|glb|obj|bf|json|html|png)` |
| Other tools | `gltf` (Blender/three.js/Godot, with bones and animations), `obj`, `vox` (MagicaVoxel), `web --cam yaw,pitch --zoom z --anim clip` (one-file 3D viewer), `serve` (live reload) |

### Safety and limits

- `BLOCKFORGE_ROOT=<dir>` confines every read and write to that folder (linked textures, Java parents,
  `..`, symlinks included). The MCP server sets it to its `--root` for every `werkstatt` call.
- Size limits: images 16384², voxel grids 64 M cells, internal render 8192 px a side, sheets 64 MP.
- `--mat "*=…"` paints around glowing texels (eyes, embers); name the bone/cube to replace them.

### Rules that keep results good

- Render and look at every result before you report it. Use a new file name per render: image
  viewers cache by name.
- `check` must show 0 errors. Read warnings; most point at real problems (floating parts,
  z-fighting, UV overlap, bones without pivot).
- Write tool output to its own folder (`-o dir --name n`); never overwrite the user's original.
- Put general `--mat` rules first and specific ones after: the last matching rule wins.
- Java block models allow one rotation axis per cube within ±45°; `java` reports what it had to drop.
- `compare`: judge the IoU with tolerance (`iou_tol`), not the strict value; reference sheets are rarely consistent between views.

### Repository layout

`src/` (Rust 2024, deps: anyhow, clap, png, serde_json, flate2), `addons/` (built-in data add-ons), `data/blocks.txt` (block colours), `examples/` (`test_mob.bf`,
`werkstatt_demo.bf`), `templates/` (biped, quadruped, flyer, spider, slime, ruestung, krone), `docs/`
(`formats.md`, `werkstatt.md`, `bauwerke.md`, `addons.md`, `ki-einrichten.md`), `skills/blockforge/SKILL.md`.
Build: `cargo build --release`. Tests: `cargo test --release`.
