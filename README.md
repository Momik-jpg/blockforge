# blockforge

Ein kleines Programm ohne Oberfläche, das Minecraft-Modelle für GeckoLib aus einer Textbeschreibung baut. Die Idee kommt von Sculta, aber blockforge arbeitet mit Würfeln und Bones statt mit Meshes, weil GeckoLib keine Meshes zeichnet.

Erstellt von **Andrin Maag (Momik)** – [github.com/Momik-jpg](https://github.com/Momik-jpg).

blockforge kann: Modelle und Bones, Animationen, Texturen mit Fell und Leuchtmaske, Vorschaubilder, eine Live-Ansicht im Browser, Export nach `.geo.json`, `.animation.json` und `.bbmodel`, Import bestehender Modelle, automatische Prüfungen und einen MCP-Server für KI-Assistenten. Formatdetails stehen in [docs/formats.md](docs/formats.md).

![Living Fox, mit blockforge gebaut](examples/umr/living_fox_preview.png)

## Lizenz und Nutzung

blockforge steht unter der [PolyForm Noncommercial License 1.0.0](LICENSE.md).

- **Erlaubt:** benutzen, weitergeben und abändern, für private, schulische, gemeinnützige und andere nicht-kommerzielle Zwecke.
- **Nicht erlaubt:** blockforge oder abgeänderte Versionen verkaufen oder kommerziell nutzen.
- **Namensnennung ist Pflicht:** Wer blockforge oder Teile davon weitergibt, muss die Lizenz und die Zeile aus [NOTICE](NOTICE) mitgeben und den Urheber klar und sichtbar nennen: *Andrin Maag (Momik), https://github.com/Momik-jpg/blockforge*.
- **Keine illegalen Zwecke:** blockforge darf nicht für rechtswidrige Zwecke verwendet werden. (Das gilt ohnehin von Gesetzes wegen. Rechtlich verbindlich sind die Bedingungen in [LICENSE.md](LICENSE.md).)

Wer blockforge kommerziell nutzen möchte, fragt bitte zuerst über GitHub nach.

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
- `render` erzeugt ein PNG-Vorschaubild ohne Blockbench (`<modell>_preview.png`, mit Textur). Standard ist ein 2x2-Blatt: vorne | Seite (von rechts) / oben | schräg. Mit `--view front|side|top|iso` gibt es eine einzelne Ansicht.
  - `--pose bone=x,y,z` dreht einen Bone zusätzlich, wie eine Animation (Grad, Blockbench-Werte). Beispiel: `--pose right_arm=90,0,0` hebt den Arm nach vorne, `-90` nach hinten.
  - `--flat` zeigt jeden Bone in einer eigenen Farbe statt der Textur.
  - `--focus head` ist eine Nahansicht: Die Kamera rahmt diesen Bone und alles, was daran hängt. So sind Augen, Schnauze oder Pfoten gross genug zum Beurteilen.
  - `--anim walk --frames 6` ist ein Filmstreifen: 6 gleichmässig verteilte Zeitpunkte der Animation in einem Bild, alle mit derselben Kamera. Ohne `--view` von der Seite.
  - `--compare alt.bf` zeigt eine ältere Fassung links (einzelne Ansicht) bzw. oben (Blatt, Filmstreifen) neben der aktuellen, mit derselben Kamera. Beide Fassungen werden mit dem aktuellen Texturgenerator gemalt.
  - Die drei lassen sich kombinieren, z. B. `render fuchs.bf --compare fuchs_alt.bf --focus head`.

## Schnellstart

```powershell
.\target\release\blockforge.exe new                       # Vorlagen anzeigen
.\target\release\blockforge.exe new quadruped wolf        # wolf.bf aus der Vierbeiner-Vorlage
.\target\release\blockforge.exe serve wolf.bf             # live im Browser ansehen
.\target\release\blockforge.exe build wolf.bf             # .geo.json, .animation.json, .png
```

Vorlagen: `biped` (Zweibeiner), `quadruped` (Vierbeiner), `flyer` (Flieger), `spider` (Spinne, 8 Beine), `slime` (Schleim). Alle haben Farben und Animationen und bestehen `check` ohne Warnung.

## In Blockbench weiterbearbeiten

```powershell
.\target\release\blockforge.exe bbmodel wolf.bf
```

Das schreibt `wolf.bbmodel` im Format «GeckoLib Animated Model» (braucht das GeckoLib-Plugin in Blockbench). Bones, Würfel, Textur (eingebettet) und Animationen kommen mit, auch Easing und Locators.

Geprüft mit Blockbench 5.2 und GeckoLib-Plugin: Die Datei öffnet sich, und Blockbench exportiert daraus genau dieselbe `.geo.json` wie blockforge. Die Animationen sind in Blockbench noch nicht einzeln angeschaut.

Zurück von Blockbench zu blockforge geht über `import` mit der `.geo.json`, die Blockbench exportiert.

## Bestehende Modelle importieren

```powershell
.\target\release\blockforge.exe import pfad\zu\mob.geo.json
```

- Wandelt eine `.geo.json` in eine `.bf` um.
- Sucht die `.animation.json` und die Textur automatisch daneben oder in den üblichen GeckoLib-Ordnern. Mit `--anim` und `--texture` kannst du sie selbst angeben.
- Danach prüft blockforge, ob die `.bf` wieder genau dieselbe Geometrie und dieselben Animationen ergibt. Getestet mit allen 742 `.geo.json` im UMR-Ordner: alle identisch.
- Was die `.bf` nicht kann, steht als `# Hinweis` oben in der Datei: Molang-Ausdrücke, Partikel, Easing-Argumente. Diese Teile werden weggelassen.
- Per-Face-UV (`face north u v b h [rot r]`), Locators (`locator name x y z [rot x y z]`) und volle Animationsnamen (`anim walk length 1 loop key animation.x.walk`) bleiben erhalten.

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

## Texturen

blockforge malt die Textur selbst aus den Farben in der `.bf`. `build` schreibt sie als `<modell>.png` (mit `--assets`: `assets/<modid>/textures/entity/`).

| Befehl | Bedeutung |
|---|---|
| `bone <name> … color #rrggbb` | Grundfarbe aller Würfel des Bones |
| `cube … color #rrggbb` | Farbe eines Würfels |
| `paint <bone>[.<cube>] [seiten…] #rrggbb` | Seiten bemalen: `top bottom front back +x -x sides all` (ohne Seite = alle) |
| `mark <bone>.<cube> <seite> u v b h #rrggbb [glow]` | Kleines Detail auf eine Fläche malen (Augen, Streifen, Innenohr). u/v vom oberen linken Rand, wie von aussen gesehen |
| `style fur 0.8 shade 0.35 density 4` | Fell aus kurzen Strähnen (dunkle Wurzel, helle Spitze) und weichen Büscheln, Licht von oben, vierfach feine Textur |
| `style noise 0.12 edge 0.3` | Pixel-Rauschen und Kanten: Oberkante der Seitenflächen heller, Unterkante dunkler |
| `style hue 8` | Hue-Shifting wie in der Pixel-Art: Schatten wandern bis zu 8° Richtung Blau-Violett, Lichter Richtung Gelb |
| `texture 64x64 file skin.png` | Eigene Textur verwenden statt malen (Pfad relativ zur `.bf`) |

Ohne Farbe bekommt jeder Bone eine Pastellfarbe. Ein gespiegelter Bone übernimmt die Farben und teilt die Textur mit dem Original. `#` mit einem Leerzeichen danach ist ein Kommentar, `#8a5a2b` ist eine Farbe.

- `texture mob.bf` schreibt nur die Textur.
- `texture mob.bf --uv-test` schreibt ein Testmuster: Jede Seite bekommt eine eigene Farbe und einen Buchstaben, R(echts) L(inks) O(ben) U(nten) V(orne) H(inten). Sieht ein Buchstabe im Spiel gespiegelt oder verkehrt aus, stimmt die UV-Ausrichtung nicht.
- `render … --uv-test` zeigt das Testmuster in der Vorschau, `--flat` zeigt einfache Farben pro Bone.
- In der Webansicht kannst du zwischen Textur, Testmuster und Farben wählen.

## Animationen

Animationen stehen in derselben `.bf`-Datei. Die Werte sind wie in Blockbench: Rotation in Grad, Position in Pixeln, Scale als Faktor. `build` schreibt zusätzlich `<modell>.animation.json`. Beim Export werden Rotation x/y und Position x automatisch für das Bedrock-Format umgedreht.

| Befehl | Bedeutung |
|---|---|
| `anim <name> length <s> [loop\|once\|hold]` | Neue Animation, in der Datei `animation.<modell>.<name>` |
| `key <bone> rot\|pos\|scale <zeit> x y z [ease <name>]` | Keyframe. Bei `scale` reicht eine Zahl. |
| `swing <bone> rot\|pos\|scale <x\|y\|z> <ausschlag> [phase p] [offset o]` | Sinus-Schwingung über die ganze Länge, z. B. Arme beim Laufen. `phase 0.5` = gegenläufig. |
| `sound <zeit> <modid:sound>` | Sound-Keyframe (braucht einen Handler im Mod) |
| `event <zeit> <text>` | Custom-Instruction-Keyframe für GeckoLib |

`ease` gilt für den Übergang **zu** diesem Keyframe. Erlaubt sind `linear`, `step`, `catmullrom` und alle `easeIn…/easeOut…/easeInOut…` mit Sine, Quad, Cubic, Quart, Quint, Expo, Circ, Back, Elastic und Bounce.

## Live-Ansicht im Browser

```powershell
.\target\release\blockforge.exe serve examples\test_mob.bf
```

Danach `http://127.0.0.1:8765/` im Browser öffnen. Die Seite zeigt das Modell in 3D und spielt die Animationen ab. Sobald die `.bf` gespeichert wird, aktualisiert sie sich von selbst. Der Server ist nur auf diesem PC erreichbar. Beenden mit Ctrl+C.

Mit `--lan` ist die Live-Ansicht auch auf dem Handy im selben WLAN erreichbar. blockforge zeigt dann die Adresse an, z. B. `http://192.168.1.23:8765/`. Fragt Windows nach der Firewall, "Private Netzwerke" erlauben:

```powershell
.\target\release\blockforge.exe serve examples\test_mob.bf --lan
```

Auf dem Handy: Wischen dreht, zwei Finger zoomen, doppelt tippen setzt die Ansicht zurück. Auf schmalen Bildschirmen steht die Steuerung unter dem Modell.

**Sicherheit:** `serve` liefert nur die Ansicht und die Modelldaten aus, keine anderen Dateien. Anfragen unter fremden Domainnamen werden abgelehnt (Schutz vor DNS-Rebinding), die Seite lässt sich nicht in fremde Seiten einbetten und lädt nichts von aussen. Mit `--lan` kann jedes Gerät im selben WLAN das Modell ansehen, also nur in vertrauenswürdigen Netzen verwenden.

`web` schreibt dasselbe als einzelne HTML-Datei, die ohne Server und ohne Internet funktioniert, aber nicht live:

```powershell
.\target\release\blockforge.exe web examples\test_mob.bf
```

Für ein Bild einer bestimmten Animationszeit: `render examples\test_mob.bf --anim walk --time 0.25`.

## MCP-Server für KI-Assistenten

`blockforge mcp` spricht das Model Context Protocol über stdio. Damit kann eine KI wie Claude Code blockforge direkt als Werkzeug benutzen und bekommt Vorschaubilder als Bild zurück.

| Werkzeug | Was es macht |
|---|---|
| `syntax` | Gibt die Anleitung zurück: ohne `topic` alles fürs Modellieren, mit `topic` nur ein Kapitel (`sprache`, `texturen`, `animationen`, `pruefregeln`, `befehle`, `alles`) |
| `template` | Listet die Vorlagen oder gibt eine als `.bf`-Text zurück, auf Wunsch mit eigenem Modellnamen |
| `check` | Prüft eine `.bf`/`.geo.json` oder direkt `.bf`-Text (`source`) |
| `info` | Bone-Baum, Würfel, UV und Animationen als JSON |
| `preview` | PNG-Bild mit Textur, Testmuster oder Farben, Pose oder Animationszeit, plus Prüfergebnis. Dazu `focus` (Nahansicht eines Bones), `frames` (Filmstreifen einer Animation) und `compare_file`/`compare_source` (Vorher-nachher) |
| `build` | Schreibt `.geo.json`, `.animation.json` und die Textur, auch direkt in einen Mod-Ordner |

**Für KIs gemacht:** Fehler und Warnungen nennen Code, Zeile und Abhilfe. Bei vertippten Namen von Bones, Würfeln, Animationen, Befehlen oder Optionen schlägt blockforge den richtigen Namen vor («Meintest du «head»?»). Die Bildlegende von `preview` beschreibt, was wo zu sehen ist.

**Sicherheit:** Der Server liest und schreibt nur innerhalb von `--root` (Standard: aktueller Ordner). Pfade ausserhalb werden abgelehnt, auch über Symlinks und über `texture … file …` in einem Modell. Er sendet nichts ins Internet.

In Claude Code einbinden (einmalig, gilt dann in allen Projekten):

```powershell
cargo build --release
claude mcp add blockforge --scope user -- "C:\Pfad\zu\blockforge\target\release\blockforge.exe" mcp --root "C:\Pfad\zu\deinen\Projekten"
```

Hinweis: Solange der Server läuft, ist die `.exe` gesperrt. Vor `cargo build --release` die Claude-Sitzungen schliessen, die blockforge benutzen.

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
| `side-name` | Warnung | Bone mit «right» oder «left» im Namen liegt auf der falschen Seite |
| `anim-bone` | Fehler | Animation bewegt einen Bone, den es nicht gibt |
| `anim-empty`, `anim-scale` | Warnung | Leere Animation, oder Scale 0 lässt einen Bone verschwinden |
| `anim-clip` | Warnung | In einer Animation steckt ein Würfel in einem anderen: mehr als 1 px zwischen unverbundenen Teilen, mehr als 2,5 px an Gelenken. Überlappungen, die schon in der Ruhepose bestehen, gelten als Absicht. |
| `gap` / `anim-gap` | Warnung | An einem Gelenk (Pivot auf der Kontaktfläche) öffnet sich in der Ruhepose oder in einer Animation eine Lücke |
| `anim-poke` | Warnung | Eine Ecke, die in der Ruhepose im Körper versteckt ist, sticht in einer Animation mehr als 0,5 px heraus. Abhilfe: tiefer einstecken, schmaler machen, Pivot tiefer setzen oder Winkel verkleinern |
| `coplanar` | Warnung | Zwei Würfel haben eine Fläche in derselben Ebene und gleicher Richtung: Das flackert im Spiel. Einen Würfel 0,25 px verschieben |
| `detached` | Warnung | Ein Teil berührt in der Ruhepose keinen anderen Teil und schwebt im Spiel neben dem Körper |
| `joint-flush` | Warnung | Ein gedrehter Kind-Bone steckt in einem gleich breiten Würfel des Eltern-Bones: Die Flächen schneiden sich und im Spiel bleibt eine feine Linie. Einen der beiden mindestens 0,5 px breiter machen |
| `anim-ground` | Warnung | Ein Teil geht in einer Animation mehr als 1 px unter den Boden (nur bei Modellen, die auf dem Boden stehen) |

`check --json` und `info --json` geben die Ergebnisse als JSON aus.

Warnungen sind Hinweise und nicht immer Fehler. Ein Item-Bone kann zum Beispiel absichtlich einen Drehpunkt neben dem Modell haben.

## Installation

Fertige Windows-Version: unter [Releases](https://github.com/Momik-jpg/blockforge/releases) `blockforge.exe` herunterladen. Oder selbst bauen:

```powershell
git clone https://github.com/Momik-jpg/blockforge
cd blockforge
cargo build --release
```

## Toolchain

Das Projekt nutzt Rust stable mit der Toolchain `x86_64-pc-windows-gnu`. `clap` läuft ohne das Feature `color`, weil dieses `windows-sys` mitbringt, und das braucht auf der GNU-Toolchain `dlltool`.
