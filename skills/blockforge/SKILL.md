---
name: blockforge
description: Minecraft-Modelle, Bauwerke und Landschaften ohne Blockbench bauen, rendern, texturieren, animieren, vergleichen und spielfertig exportieren mit dem blockforge-CLI oder seinem MCP-Server.
---

# blockforge als Blockbench-Ersatz

1. `blockforge spec` lesen (kurz), dann nur das passende Kapitel: `spec modell`, `werkstatt`, `bau`, `terrain`, `schleifen`, `addon`, `netz`. Bauwerke und Landschaften sind `.bau`-Dateien mit eigenem Prüfer (`bau check`) und Bild (`bau render`).
2. Modell als `.bf` schreiben. Koordinaten in Modellpixeln, y oben, front = -z, rechte Mob-Seite = +x. Schräge Teile mit `rod … from … to …`, runde mit `sphere`/`cylinder`.
3. Nach jeder Änderung `blockforge check` und ein Bild ansehen: `render --view sheet --aa 2 -o a.png`, Details mit `--cam yaw,pitch --zoom 3 --center x,y,z`. Bildnamen wechseln, sonst zeigt die Bildansicht alte Bilder.
4. Mit Vorlage: `compare modell vorlage.png --view front@… --view left@…`; Ziel ist IoU mit Toleranz, nicht streng. Differenzbild ansehen.
5. Textur: `paint --repack 10 --mat "*=pelt" …` mit Relief-Materialien (steel gold bronze hide pelt timber rock ashlar velvet crystal bone mail jelly), flächig: scales, plates und weitere (`paint --list x`). Rüstung und Krone: `new ruestung|krone`, dann `addon run minecraft/ruestung`. Spezifische Regeln nach den allgemeinen. Augen/Glut mit `eye`/`glow` (setzt Glowmask).
6. Animation: `anim walk` (Füsse stehen fest, nennt das Tempo), `anim gen` (walk, idle, fly, attack, roar, hurt, death), `anim mirror`, `anim simplify`, `check --summary` (Schleifen, Sprünge), prüfen mit `render --anim <clip> --time t`.
Fremde Modelle (.bbmodel, Java-Block/Item-.json, .vox) direkt als Eingabe nehmen oder mit `convert` umwandeln; `edit`, `optimize` und `tex` statt Handarbeit in Blockbench.
7. Abgabe: `pack --assets <resources> --modid <id> --id <mob>` (Prüfung muss ok sein), `gltf` für andere Programme.

Regeln: Nie ein Ergebnis zeigen, das nicht selbst gerendert und angesehen wurde. Prüfer-Warnungen lesen, Fehler beheben. Werkzeuge mit `-o ordner --name n` in einen eigenen Ordner schreiben, Original nicht überschreiben.

Im MCP-Server heissen die Werkzeuge `syntax check info preview build spec werkstatt`; `werkstatt` nimmt `steps` (mehrere Befehlszeilen in einem Aufruf) oder `command` und `args`.
