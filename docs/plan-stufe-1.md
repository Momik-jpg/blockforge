# blockforge – Plan Stufe 1: Modell und Bones

Stand: 15.12.2026. Formatdetails stehen in [formats.md](formats.md).

## 1. Ziel

Ein kleines Rust-Programm ohne Oberfläche. Es liest eine Textbeschreibung eines Modells und schreibt eine `.geo.json`, die GeckoLib direkt laden kann.

**Woran wir erkennen, dass es funktioniert:**

- `blockforge build test_mob.bf` erzeugt eine gültige `test_mob.geo.json`.
- Die Datei öffnet in Blockbench mit dem GeckoLib-Plugin ohne Fehler. Bones, Pivots und Würfel sitzen dort, wo sie in der `.bf` stehen.
- `blockforge check` findet absichtlich eingebaute Fehler zuverlässig. Dazu gehören ein Rumpf, der am Arm-Bone hängt, ein Pivot ausserhalb des Würfels, doppelte Bone-Namen und eine Box-UV, die über den Texturrand ragt.
- Der Test aus dem Handbuch: Beim Arm-Bone darf nur der Arm hängen, nicht der Rumpf. `check` meldet es, wenn ein Kind-Würfel falsch zugeordnet ist.

**Ziel-Version:** Zuerst GeckoLib 4 für MC 1.20.1, weil UMR mit `geckolib_version=4.8.x` arbeitet. GeckoLib 5 kommt als Option `--target gl5` dazu. Die Geometrie ist bei beiden gleich, nur die Ordnerpfade unterscheiden sich.

## 2. Beschreibungssprache `.bf` (Entwurf)

Die Idee kommt von Sculta: Teile werden mit Namen angesprochen statt mit Zahlenindizes. Positionen sind relativ zu anderen Teilen («auf», «neben»), damit eine KI nicht jede Koordinate selbst ausrechnen muss.

```
model test_mob
texture 64x64

bone body pivot 0 12 0
  cube torso size 8 12 4 at 0 12 0            # Unterkante Mitte bei y=12

bone head parent body pivot 0 24 0
  cube skull size 8 8 8 on body.torso top     # sitzt bündig oben auf dem Rumpf

bone right_arm parent body pivot -6 22 0
  cube arm size 4 12 4 on body.torso -x align top

mirror right_arm -> left_arm                  # spiegelt Bone, Würfel und UV

bone right_leg parent body pivot -2 12 0
  cube leg size 4 12 4 below body.torso align -x
mirror right_leg -> left_leg
```

- **Einheiten:** Pixel, so wie in Blockbench (1 Block = 16).
- **Koordinaten:** Editor-Raum wie in Blockbench, Y zeigt nach oben. Die X-Spiegelung für die Bedrock-Datei übernimmt blockforge, siehe formats.md.
- **Selektoren:** `bone.cube` oder nur `cube`, wenn der Name eindeutig ist. Seiten heissen `top`, `bottom`, `front` (= −z), `back` (= +z), `+x`, `-x`, `+y`, `-y`, `+z`, `-z`. «links» und «rechts» gibt es absichtlich nicht, weil sie je nach Blickrichtung verwirren.
- **Optionen pro Würfel:** `inflate`, `rotate x y z`, `pivot`, `mirror`, `uv u v` (manuell), `gap`.
- Würfel ohne `uv` bekommen immer automatisch eine Box-UV. `uv auto` ist erlaubt, ändert aber nichts.

Die vollständige Syntax steht im README.

## 3. Aufbau des Programms

```
blockforge/
  src/
    main.rs        CLI: build, check, info
    parse.rs       .bf → Syntaxbaum, mit Zeilennummern bei Fehlern
    model.rs       internes Modell (Bones, Würfel, Editor-Raum)
    layout.rs      relative Platzierung (on/beside/below) → absolute Koordinaten
    mirror.rs      Spiegeln links/rechts
    uv.rs          Box-UV-Grössen und automatisches Packen
    validate.rs    Prüfregeln
    export/geo.rs  Bedrock-.geo.json 1.12.0 (X-Flip, Pivot immer gesetzt)
  tests/           Beispiel-.bf und erwartete .geo.json
```

**Bibliotheken:**
- `serde` und `serde_json` für JSON
- `clap` für die Kommandozeile
- `anyhow` und `thiserror` für Fehlermeldungen

Diese Bibliotheken sind kostenlos und weit verbreitet. Sie werden beim ersten `cargo build` von crates.io geladen.

## 4. Prüfregeln (`check`)

1. Bone-Namen sind eindeutig, und jeder Parent existiert. Es gibt keine Zyklen.
2. Jeder Würfel gehört zum richtigen Bone. Würfel, die laut Platzierung zu einem anderen Teil gehören, lösen eine Warnung aus.
3. Der Pivot eines Gliedmassen-Bones liegt am Gelenk, also innerhalb oder am Rand des eigenen Würfels.
4. Box-UV liegt innerhalb der Textur, und keine zwei Würfel überlappen.
5. Würfelgrössen sind > 0, und Box-UV-Grössen werden wie in GeckoLib abgerundet (siehe formats.md).
6. Kein Mesh-Element, weil GeckoLib 4 und 5 keine Meshes zeichnen.
7. Die speziellen Bone-Namen (`head`, `armorHead` …) sind richtig geschrieben, wenn sie verwendet werden.

## 5. Vorgehen

1. CLI-Gerüst und Bibliotheken
2. Parser mit Tests (Fehler mit Zeilennummer)
3. Modell und Platzierung mit Tests
4. Export `.geo.json` mit Vergleichstest gegen eine von Hand geprüfte Datei
5. Spiegeln und Box-UV
6. `check` mit Testfällen für jeden Fehler
7. Test-Mob bauen und in Blockbench öffnen (Sichtprüfung, sobald Blockbench mit Plugin läuft)

**Wird nicht in Stufe 1 gemacht:** Animationen, Vorschaubilder, Texturen malen, `.bbmodel`, MCP-Server. Diese folgen in Stufe 2 bis 5.

## 6. Offene Punkte

- In Minecraft ist noch nichts getestet. Die Formatregeln stammen aus dem Quellcode von GeckoLib und Blockbench.
- Die Sichtprüfung braucht Blockbench mit dem GeckoLib-Plugin. Im Moment ist in Blockbench kein GeckoLib-Format sichtbar.
