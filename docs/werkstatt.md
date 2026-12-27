# Werkstatt: Arbeitsablauf und Details

blockforge ersetzt Blockbench samt Add-ons für alles, was sich als Befehl ausdrücken lässt. Die Werkzeuge stammen aus dem Bau des Glutdrachen (vorher Python-Skripte: `zusammenbau.py`, `ao_pass.py`, `textur_hd.py`, `spielfertig.py`, `b2m_diff.py`, `carve.py`, `anim_drache.py`, Blender-Renders) und laufen jetzt in Rust, ohne Python, Blender oder Browser.

| Früher (Skript) | Jetzt |
|---|---|
| `zusammenbau.py` (Teile, Schnittkästen, Texturen stapeln) | `blockforge merge … --cut` |
| `ao_pass.py` | `blockforge bake-ao` |
| `textur_hd.py` (UV neu packen, nach Material malen) | `blockforge repack` + `blockforge paint` |
| `spielfertig.py` (assets, Zweierpotenz, Glowmask, Prüfung) | `blockforge pack` |
| `b2m_diff.py` / `voxfit.py` (Umriss-IoU) | `blockforge compare` |
| `carve.py` (Visual Hull) | `blockforge carve` |
| `render_blender.py`, `shot.js` | `blockforge render` (Studio, Kamera, Zoom, Rundum) |
| Blender-Export | `blockforge gltf` / `obj` |
| Spiegeln/Generieren in `anim_drache.py` | `blockforge anim mirror|gen|bake|speed` |
| Blockbench öffnen und exportieren | `blockforge convert x.bbmodel y.geo.json` (oder jedes andere Ziel) |
| Blockbench-Optimize-Plugin | `blockforge optimize` |
| Farbvarianten in einem Malprogramm | `blockforge tex --hue …` |

## Typischer Ablauf für einen Mob

1. **Bauen**: `.bf` schreiben (Würfel, `rod`, `sphere`, `cylinder`) oder `carve` aus Vorlage-Ansichten als Massvorlage.
2. **Prüfen**: `check`, dann `render --view sheet --aa 2` und `render --view viewer --unlit` (so sieht es im Web-Viewer aus).
3. **Vergleichen**: `compare modell vorlage.png --view front@x,y,b,h --view left@…`. Gibt IoU streng und mit Toleranz, plus Differenzbild (rot = fehlt, blau = zu viel).
4. **Textur**: `paint --repack 8 --mat … --ao .5` (Per-Face-UV, Material-Rampen, Schatten). Regeln: `bone[.cube][@seite][x0,y0,z0,x1,y1,z1]=material[:#farbe][:zelle]`, die letzte passende Regel gewinnt. `paint --list x` zeigt die Materialien. Trifft eine Regel nichts, bricht `paint` ab und nennt die Würfelnamen.
   Die Relief-Materialien (`steel gold bronze hide pelt timber rock ashlar velvet crystal bone mail jelly`) zeichnen eine Höhenkarte (Fase, Naht, Strähne, Maserung, Kratzer) und beleuchten sie von oben links. Am schönsten mit `--repack 8` bis `12`; bei wenig Texeln fallen feine Einzelheiten von selbst weg. Zusätze: `:glatt`, `:rand`, `:lamellen`, `:gravur`, `:rand#d9a441` für eine zweite Farbe am Rand.
5. **Animation**: `anim walk` baut einen Gang, bei dem jeder Fuss fest am Boden steht, solange er trägt. Knie und Füsse werden berechnet (Knochen `right_leg`, darunter `right_shin`, darunter `right_foot`; steife Beine gehen auch). Der Befehl nennt das Tempo, bei dem im Spiel nichts rutscht. `anim gen` für einen Start, `anim mirror --offset .5` für Gegenseiten, `render --anim walk --time .25` zum Prüfen. `check --summary` findet Schleifen, die am Ende rucken, und Sprünge in einem einzelnen Bild. `anim simplify` entfernt überflüssige Schlüsselbilder.
6. **Ausliefern**: `pack --assets <resources> --modid usless_mobs --id <mob>`; `gltf` für Blender, three.js oder Godot.

## Kamera

`--cam yaw,pitch` in Grad: yaw 0 = von vorne, 90 = von rechts (+x), 180 = von hinten. Benannte Ansichten: `front back side|right left top bottom iso iso-left iso-back viewer` (viewer = -30, 12 wie der Web-Viewer). Mehrere `--cam` ergeben einen Bogen, `--cols` legt die Spalten fest.

## Vergleich und Schnitzen mit Bildbögen

Ein Ausschnitt wird mit `@x,y,b,h` angegeben, Spiegeln/Drehen mit `:flipx`, `:flipy`, `:rot180` (z. B. Draufsichten, die Kopf-oben gezeichnet sind). Der Hintergrund wird vom Rand her geflutet, helle Bauchflächen zählen also nicht als Hintergrund. `--bg-tol` steuert, wie ähnlich ein Pixel dem Rand sein muss.

Grenzen: `carve` liefert eine Visual Hull; dünne, schräge Flächen (Flughäute) werden zu Keilen. Als Massvorlage gut, als Endmodell Teile von Hand bauen.

## Glowmask

`<name>_glowmask.png` neben der Textur wird beim Laden gelesen, beim Malen (`eye`, `glow`) neu gesetzt und von `pack` und `gltf` (Emission) mitgenommen.

## Sicherheit und Grenzen

- **Ordner-Sandbox:** Setzt man `BLOCKFORGE_ROOT=<ordner>`, liest und schreibt blockforge nur noch
  darin – auch über verlinkte Texturen, Java-Eltern-Modelle, `..` und Symlinks. Der MCP-Server setzt
  die Variable für jeden `werkstatt`-Aufruf auf seinen `--root`, eine KI kommt also nicht an Dateien
  ausserhalb des Projekts. Ohne die Variable (normale Kommandozeile) gibt es keine Einschränkung.
- **Grössen-Grenzen** gegen Abstürze und Speicherfresser: Bilder/Texturen höchstens 16384 x 16384
  (wird schon im PNG-Kopf geprüft), Voxel-Gitter (`carve`, `vox`) höchstens 64 Mio. Zellen,
  `.vox` höchstens 2048 je Achse, Render intern höchstens 8192 px je Seite (`--aa` wird sonst
  verkleinert), Bilderbögen höchstens 64 Megapixel, `sphere … step` höchstens 256 Schichten.
  Kaputte `.vox`-Dateien geben eine Fehlermeldung statt eines Absturzes.
- **paint und Glühen:** Eine Platzhalter-Regel wie `--mat "*=scales"` malt um leuchtende Texel
  (Augen, Glut) herum. Wer sie ersetzen will, nennt den Knochen oder Würfel ausdrücklich
  (`--mat "kopf.auge*=scales"`) oder nimmt die Vorlagen `eye`/`glow`.
