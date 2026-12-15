# blockforge

Ein kleines Programm ohne Oberfläche, das Minecraft-Modelle für GeckoLib aus einer Textbeschreibung baut. Die Idee kommt von Sculta, aber blockforge arbeitet mit Würfeln und Bones statt mit Meshes, weil GeckoLib keine Meshes zeichnet.

Stand: **Stufe 1**, also Modell und Bones. Animationen, Vorschaubilder, Texturen, `.bbmodel` und der MCP-Server folgen. Siehe [docs/plan-stufe-1.md](docs/plan-stufe-1.md) und die Formatdetails in [docs/formats.md](docs/formats.md).

## Befehle

```powershell
cargo build --release
.\target\release\blockforge.exe build examples\test_mob.bf
.\target\release\blockforge.exe check examples\test_mob.bf
.\target\release\blockforge.exe check pfad\zu\modell.geo.json
.\target\release\blockforge.exe info examples\test_mob.bf
.\target\release\blockforge.exe build mob.bf --assets ..\UMR\src\main\resources --modid usless_mobs
```

- `build` schreibt eine `.geo.json` im Format 1.12.0. Sie funktioniert mit GeckoLib 4 und 5. Bei Fehlern bricht `build` ab, bei Warnungen auch, ausser mit `--force`.
- `--target gl4` (Standard) schreibt nach `assets/<modid>/geo/`, `--target gl5` nach `assets/<modid>/geckolib/models/`.
- `check` prüft eine `.bf` oder eine bestehende `.geo.json`. Der Exit-Code ist 1, wenn es Fehler gibt.
- `info` zeigt den Bone-Baum, die Würfel und wie viel der Textur belegt ist.
- `render` erzeugt ein PNG-Vorschaubild ohne Blockbench. Standard ist ein 2x2-Blatt: vorne | Seite (von rechts) / oben | schräg. Mit `--view front|side|top|iso` gibt es eine einzelne Ansicht.
  - `--pose bone=x,y,z` dreht einen Bone zusätzlich, wie eine Animation (Grad, Blockbench-Werte). Beispiel: `--pose right_arm=90,0,0` hebt den Arm nach vorne, `-90` nach hinten.
  - Jeder Bone bekommt eine eigene Farbe. Texturen zeigt die Vorschau noch nicht.

## Sprache `.bf`

Koordinaten sind wie in Blockbench: Pixel, Y zeigt nach oben, `front` ist −z. `#` leitet einen Kommentar ein.

| Befehl | Bedeutung |
|---|---|
| `model <name>` | Modellname, daraus wird `geometry.<name>` |
| `texture 64x64` | Texturgrösse (Standard 64x64) |
| `bone <name> [parent <p>] [pivot x y z] [rotate x y z]` | Bone. Der Parent muss vorher definiert sein. |
| `cube <name> size w h d <position> [optionen]` | Würfel im zuletzt definierten Bone |
| `mirror <quelle> -> <ziel>` | Kopiert einen Bone gespiegelt an x = 0. Die Box-UV wird geteilt und `mirror` gesetzt. |

**Position (genau eine):**
- `at x y z`: Mitte der Unterseite
- `from x y z`: kleinste Ecke
- `on <bone.cube> <seite>`: bündig an der Seite eines anderen Würfels, auf den anderen Achsen zentriert
- `above <bone.cube>` und `below <bone.cube>`: Kurzform für `on … top` und `on … bottom`

**Optionen:**
- `align <seite> [seite…]`: bündig an diesen Seiten statt zentriert
- `gap g`: Abstand zum Bezugswürfel
- `rotate x y z`: Rotation des Würfels
- `pivot x y z`: Drehpunkt des Würfels
- `inflate f`: vergrössert den Würfel rundum
- `mirror`: spiegelt die UV
- `uv u v`: setzt die Box-UV von Hand

Seiten: `top bottom front back +x -x +y -y +z -z`

**Links und rechts:** Der Mob schaut nach `front` (−z). Seine **rechte** Seite ist deshalb **+x**, die linke −x, so wie bei `geometry.humanoid` in Bedrock. Liegt ein Bone mit «right» oder «left» im Namen auf der falschen Seite, meldet `check` die Warnung `side-name`.

## Prüfregeln (`check`)

| Code | Stufe | Was |
|---|---|---|
| `bone-name`, `cube-name`, `parent` | Fehler | Doppelte Namen, fehlender Parent, Zyklus |
| `size` | Fehler | Negative Grösse oder mindestens zwei Achsen = 0 |
| `uv-bounds`, `uv-overlap`, `uv-missing` | Fehler | Box-UV ausserhalb der Textur, überlappend oder fehlend |
| `mesh` | Fehler | `poly_mesh` vorhanden. GeckoLib zeichnet keine Meshes. |
| `wrong-bone` | Warnung | Ein Würfel enthält das Gelenk eines Vorfahren, aber nicht das eigene. Beispiel: Der Rumpf hängt am Arm-Bone und bewegt sich beim Armheben mit. |
| `pivot` | Warnung | Das Gelenk liegt weder bei den eigenen Würfeln noch bei denen der Kinder |
| `special-name` | Warnung | `Head` statt `head`, `armorhead` statt `armorHead` |
| `empty-bone` | Warnung | Bone ohne Würfel und ohne Kinder |

Warnungen sind Hinweise und nicht immer Fehler. Ein Item-Bone kann zum Beispiel absichtlich einen Drehpunkt neben dem Modell haben.

## Toolchain

Das Projekt nutzt Rust stable mit der Toolchain `x86_64-pc-windows-gnu`. `clap` läuft ohne das Feature `color`, weil dieses `windows-sys` mitbringt, und das braucht auf der GNU-Toolchain `dlltool`.
