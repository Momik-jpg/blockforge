# blockforge

**English:** blockforge is a headless Blockbench for AI agents and the command line. One Rust binary builds, edits, textures, animates, renders, compares and exports Minecraft models (GeckoLib entities, Bedrock geometry, Java block/item models). It reads `.bbmodel`, `.geo.json`, Java model `.json` and MagicaVoxel `.vox`, turns glTF meshes into cubes or blocks, writes all of those plus glTF/OBJ, builds structures and terrain from text (`.bau` to `.nbt`/`.schem`/heightmaps), and ships an MCP server for Claude, Codex, Cursor, Gemini and VS Code. Agents: start with [AGENTS.md](AGENTS.md) and `blockforge spec`.

Ein kleines Programm ohne Oberfläche, das Minecraft-Modelle für GeckoLib aus einer Textbeschreibung baut. Die Idee kommt von Sculta, aber blockforge arbeitet mit Würfeln und Bones statt mit Meshes, weil GeckoLib keine Meshes zeichnet.

Stand: **Werkstatt**. blockforge ist für Blockbench, was Sculta für Blender ist: alles, was man sonst in Blockbench und seinen Add-ons macht, geht hier über Befehle, ohne Oberfläche. Modell bauen (auch Stäbe, Kugeln, Zylinder), Studio-Bilder aus jeder Richtung, Umgebungsschatten in die Textur backen, UVs neu packen (Per-Face, HD), Materialien malen, Teile zusammenbauen, spielfertig in den Mod packen, glTF/OBJ für Blender, mit einem Vorlagebild vergleichen, aus Ansichten schnitzen, MagicaVoxel importieren, Animationen spiegeln, backen und erzeugen. Alles auch als MCP-Werkzeug. Dazu kommen Bauwerke und Landschaften ([docs/bauwerke.md](docs/bauwerke.md)), 3D-Netze als Würfel oder Blöcke, Trefferboxen, Symbole und eigene Add-ons ([docs/addons.md](docs/addons.md)). Übersicht auf einen Blick: `blockforge spec`, danach gezielt `blockforge spec <kapitel>`. Details in [docs/werkstatt.md](docs/werkstatt.md), Formate in [docs/formats.md](docs/formats.md).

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
- `render` erzeugt ein PNG-Vorschaubild ohne Blockbench (`<modell>_preview.png`, mit Textur, Glowmask und Transparenz). Standard ist ein 2x2-Blatt: vorne | Seite (von rechts) / oben | schräg. Mit `--view front,side,back,left,top,bottom,iso,viewer` gibt es einzelne Ansichten, mit `--cam yaw,pitch` jede Richtung, mit `--zoom 3 --center x,y,z` Nahaufnahmen, mit `--turntable 8` einen Rundum-Bogen.
  - `--pose bone=x,y,z` dreht einen Bone zusätzlich, wie eine Animation (Grad, Blockbench-Werte). Beispiel: `--pose right_arm=90,0,0` hebt den Arm nach vorne, `-90` nach hinten.
  - `--flat` zeigt jeden Bone in einer eigenen Farbe statt der Textur.
  - `--focus head` ist eine Nahansicht: Die Kamera rahmt diesen Bone und alles, was daran hängt. So sind Augen, Schnauze oder Pfoten gross genug zum Beurteilen.
  - `--anim walk --frames 6` ist ein Filmstreifen: 6 gleichmässig verteilte Zeitpunkte der Animation in einem Bild, alle mit derselben Kamera. Ohne `--view` von der Seite.
  - `--compare alt.bf` zeigt eine ältere Fassung links (einzelne Ansicht) bzw. oben (Blatt, Filmstreifen) neben der aktuellen, mit derselben Kamera. Beide Fassungen werden mit dem aktuellen Texturgenerator gemalt.
  - Die drei lassen sich kombinieren, z. B. `render fuchs.bf --compare fuchs_alt.bf --focus head`.
  - `--unlit` zeigt das Modell ohne Licht wie der Web-Viewer, `--ao .6` legt Bildschirm-Schatten in die Ecken, `--aa 2` glättet Kanten, `--transparent` gibt einen durchsichtigen Hintergrund.

## Schnellstart

```powershell
.\target\release\blockforge.exe new                       # Vorlagen anzeigen
.\target\release\blockforge.exe new quadruped wolf        # wolf.bf aus der Vierbeiner-Vorlage
.\target\release\blockforge.exe serve wolf.bf             # live im Browser ansehen
.\target\release\blockforge.exe build wolf.bf             # .geo.json, .animation.json, .png
```

Bauwerke: `new haus`, `new turm`, `new insel` (als `.bau`). Vorlagen für Modelle: `biped` (Zweibeiner), `quadruped` (Vierbeiner), `flyer` (Flieger), `spider` (Spinne, 8 Beine), `slime` (Schleim). Alle haben Farben und Animationen und bestehen `check` ohne Warnung.

## In Blockbench weiterbearbeiten

```powershell
.\target\release\blockforge.exe bbmodel wolf.bf
```

Das schreibt `wolf.bbmodel` im Format «GeckoLib Animated Model» (braucht das GeckoLib-Plugin in Blockbench). Bones, Würfel, Textur (eingebettet), Leuchtmaske und Animationen kommen mit, auch Easing und Locators. Ohne Plugin: `bbmodel wolf.bf --format bedrock`. Das öffnet sich in jedem Blockbench direkt; Easing-Kurven werden dabei in einzelne Schlüsselbilder umgerechnet.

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

## Werkstatt (Blockbench-Ersatz)

Alle Werkstatt-Befehle nehmen eine `.bf` oder eine `.geo.json`. Animation, Textur und Glowmask (`<name>_glowmask.png`) werden daneben oder im GeckoLib-Ordnerbaum (`../animations`, `../textures/entity`) gefunden. Ausgabe mit `-o ordner` und `--name`, zusätzlich als `.bf` mit `--bf`.

```powershell
blockforge render drache.geo.json --view sheet --aa 2 --ao .6        # Studio-Bogen
blockforge render drache.geo.json --cam 30,10 --zoom 3.5 --center 0,30,4 -o kopf.png
blockforge bake-ao drache.geo.json                                    # Schatten in die Textur
blockforge repack drache.geo.json --density 8                         # Per-Face-UV, 8 Texel pro Pixel
blockforge paint drache.geo.json --repack 8 --mat "*=scales" --mat "*horn*=horn:#d65a0f" --mat "bauch*@front=plates" --ao .5
blockforge merge rumpf.geo.json kopf.bf fluegel.geo.json --cut -4,20,-10,4,30,0 -o zb --name drache
blockforge pack zb/drache.geo.json --assets ..\UMR\src\main\resources --modid usless_mobs --id glutdrache
blockforge gltf drache.geo.json                                       # .glb mit Knochen + Animationen
blockforge compare drache.geo.json vorlage.png --view front@40,45,420,400 --view left@455,45,600,400
blockforge carve front=v.png side=s.png top=o.png:rot180 --height 44 --cell .5 -o roh
blockforge vox pilz.vox --bf
blockforge anim mirror drache.geo.json --clip walk --offset .5        # rechts -> links, halber Takt
blockforge anim gen wolf.bf --clip walk                               # aus Bone-Namen: walk, idle, fly, attack, roar, hurt, death
blockforge anim simplify wolf.bf --tol 0.25                          # weniger Schlüsselbilder, gleiche Bewegung
blockforge check wolf.bf --summary                                   # eine Zeile je Animation und Art von Fund
```

| Befehl | Was es macht | Blockbench-Gegenstück |
|---|---|---|
| `render` | Software-Renderer mit Licht, AO, Umrissen, Kanten­glättung, Transparenz, Glowmask, jede Kamera, Rundum-Bogen | Vorschau, Screenshot-Add-on |
| `bake-ao` | Umgebungsschatten pro Texel per Strahlen gegen alle Würfel (Glühen und Durchsichtiges bleiben) | AO-Bake-Add-ons |
| `repack` | Alle Flächen auf eigene UV-Inseln, wählbare Texel­dichte, Textur wird umgerechnet | „Per-Face UV“, Auto-UV, Textur-Upscale |
| `paint` | 14 Materialien (Schuppen, Platten, Horn, Flughaut, Auge, Glut, Kralle, Fell, Stein, Holz, Metall, Stoff, Leder, flach), Regeln pro Bone/Würfel/Seite/Raum | Malwerkzeuge, Textur-Generator-Add-ons |
| `merge` | Teile zusammensetzen: gemeinsame Bones, Textur stapeln, Würfel im Schnittkasten entfernen, Animationen vereinen | Modelle zusammenführen |
| `pack` | Spielfertig in `assets/<modid>/…`: Zweierpotenz-Textur, Glowmask, Clip-Namen `animation.<id>.<clip>`, Prüfung | Export GeckoLib |
| `gltf` / `obj` | `.glb` mit Knochen, Ruhe­drehungen, Locators, allen Animationen, Glühen als Emission (gltf-validator: 0 Fehler) / OBJ+MTL | glTF/OBJ-Export |
| `compare` | Umriss-IoU gegen ein Vorlagebild pro Ansicht, mit Toleranz, Farbabstand und Differenzbild | – |
| `carve` | Visual Hull aus 2–6 Ansichten, Farben aus der passenden Ansicht, gierige Würfel | Bild-zu-Modell-Add-ons |
| `vox` | MagicaVoxel `.vox` zu Würfeln mit Textur | MagicaVoxel-Import |
| `anim` | `mirror` (links/rechts, auch `_vr/_hl`), `bake` (feste Bildrate), `speed`, `gen idle|walk|fly` | Animator-Werkzeuge |
| `java` | Java-Edition-Block/Item-Modell mit Anzeige-Einstellungen (Hand, GUI, Boden), direkt in `assets/<modid>/models/…` | Export Java Block/Item |
| `convert` | Umwandeln nach Endung: `.geo.json .bbmodel .glb .obj .bf .json .html .png` | „Exportieren als …“ |
| `edit` | verschieben, skalieren, Bones umbenennen, löschen, neu einhängen, Ruhedrehung, auf den Boden stellen | Verschieben-/Skalieren-Werkzeuge, Outliner |
| `optimize` | verdeckte Würfel und Flächen entfernen, nur wo nichts animiert wird oder alles zusammen bewegt | Optimize-Plugin |
| `tex` | Farbvarianten (Farbton, Sättigung, Helligkeit, Tönung; Glühen bleibt) und Auflösung ändern | Textur anpassen, Resize |

**Eingaben:** Alle Befehle lesen `.bf`, `.geo.json`, Blockbench-Projekte `.bbmodel` (jedes Format, eingebettete Texturen und Animationen) und Java-Block/Item-Modelle (`parent`-Kette und Texturen werden im `assets`-Ordner gefunden). Geprüft mit Amboss, Glocke, Braustand, Lagerfeuer, Kessel, Komposter, Schleifstein, Trichter, Laterne, Lesepult, Treppe und Steinsäge aus Minecraft 26.4.1.

Neue Formen in `.bf` (werden beim Bauen in normale Würfel zerlegt, GeckoLib-tauglich):

```text
rod horn from 2 17 -9 to 4 22 -6 thick 1          # gedrehter Stab von A nach B
sphere kopf at 0 15 -9 radius 3.5                 # achteckige Kugel aus Scheiben
cylinder bein at 3 0 -4 radius 1.4 height 7       # Achteck-Säule, axis x|y|z
```

Beispiel: [examples/werkstatt_demo.bf](examples/werkstatt_demo.bf).

### Neu in 0.6: Materialien mit Relief, Rüstungen, Gehen ohne Rutschen

![Rüstung, Krone und alle Materialien](docs/bilder/material-0-6.png)

```bash
blockforge paint wolf.bf --repack 10 --mat "*=pelt" --mat "*horn*=bone"          # 13 Materialien mit eigenem Relief und Licht
blockforge paint helm.bf --repack 10 --mat "*=steel:gravur:rand#d9a441"           # Zusätze: glatt, rand, lamellen, gravur
blockforge new ruestung ritter && blockforge addon run minecraft/ruestung in=ritter.bf name=ritter out=fertig
blockforge anim walk wolf.bf --length 1                                         # Füsse stehen fest, nennt das passende Tempo
```

### Neu in 0.5: Bauwerke, Netze, Add-ons

```powershell
blockforge bau render haus.bau -o haus.png                    # Bauwerk ansehen; bau check, bau build, bau pack
blockforge terrain volcano --size 128x90x128 -o v.nbt --render v.png
blockforge mesh statue.glb --height 32 --cell 2 --colors 8    # Netz aus Sculta, Bob oder Blender -> Würfel
blockforge mesh statue.glb --blocks statue.nbt --height 20    # Netz -> Minecraft-Blöcke
blockforge check wolf.bf --slits --profile umr/mob            # Spalten finden, Stilregeln eines Add-ons
blockforge anim ground wolf.geo.json                          # Füsse aus dem Boden heben
blockforge hitbox wolf.geo.json                               # sized(b, h), Reichweite je Angriff, VoxelShape
blockforge icon wolf.geo.json --size 32                       # Inventarsymbol
blockforge sprite schwert.png --length 32 --thick 0.8         # gezeichnetes Item als flaches Modell
blockforge tex wolf.geo.json --ramp minecraft/glut            # Farbvariante aus einer Farbreihe
blockforge batch -c "check wolf.bf" -c "render wolf.bf -o w.png"
blockforge addon run umr/mob in=wolf.bf                       # Rezept: prüfen, Trefferbox, Bild
```

In `.bf` und `.bau` gibt es Werte, Schleifen und Bauteile (`let`, `repeat`, `if`, `part`, `use`, `include`, `{Formeln}`): `blockforge spec schleifen`.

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
| `spec` | Kurzfassung mit Kapitelliste; mit `topic` nur ein Kapitel: `modell`, `werkstatt`, `bau`, `terrain`, `schleifen`, `addon`, `netz` |
| `werkstatt` | Mit `steps` mehrere Befehle in einem Aufruf (spart Zeit und Tokens). Führt `bau`, `terrain`, `mesh`, `icon`, `sprite`, `hitbox`, `addon`, `check`, `render`, `bake-ao`, `repack`, `paint`, `merge`, `pack`, `gltf`, `obj`, `compare`, `carve`, `vox`, `anim`, `java`, `convert`, `edit`, `optimize`, `tex`, `import`, `web` oder `bbmodel` aus (Argumente wie auf der Kommandozeile; bei `render -o x.png` kommt das Bild zurück) |

**Für KIs gemacht:** Fehler und Warnungen nennen Code, Zeile und Abhilfe. Bei vertippten Namen von Bones, Würfeln, Animationen, Befehlen oder Optionen schlägt blockforge den richtigen Namen vor («Meintest du «head»?»). Die Bildlegende von `preview` beschreibt, was wo zu sehen ist.

**Sicherheit:** Der Server liest und schreibt nur innerhalb von `--root` (Standard: aktueller Ordner). Pfade ausserhalb werden abgelehnt, auch über Symlinks und über `texture … file …` in einem Modell. Er sendet nichts ins Internet.

Einrichtung für Claude Desktop, Codex, Cursor, Gemini CLI und VS Code: [docs/ki-einrichten.md](docs/ki-einrichten.md).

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
