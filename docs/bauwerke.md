# Bauwerke und Landschaften

`.bau` ist die zweite Sprache von blockforge: Gebäude, Ruinen, Dungeons und Landschaften als Text, eine Form je Zeile. Alle Befehle stehen kurz in `blockforge spec bau` und `blockforge spec terrain`. Hier steht, wie man damit arbeitet.

```powershell
blockforge new turm burg                                   # Vorlagen: haus, turm, insel
blockforge bau check burg.bau --light                      # schwebende Teile, Räume ohne Eingang, dunkle Böden
blockforge bau render burg.bau -o b1.png                   # vier Ansichten mit Sonne, Schatten, Glas, Wasser
blockforge bau render burg.bau --view se --keep "y<6" --night -o b2.png   # hineinsehen, bei Nacht
blockforge bau cut burg.bau y=17                           # Grundriss als Text
blockforge bau build burg.bau -o burg.nbt -o burg.schem    # Strukturblock, WorldEdit
blockforge bau pack burg.bau --res src\main\resources --modid meinmod --biomes "#minecraft:is_forest"
blockforge terrain alpine --size 256x120x256 --seed 7 -o berge.nbt --render berge.png
blockforge terrain islands --size 1009x64x1009 -o hoehen.png -o hoehen.r16    # Höhenbild für Unreal
```

## Prüfer

| Code | Bedeutung |
|---|---|
| `bau-schwebt` | Teile ohne Verbindung zum Rest oder zum Boden |
| `bau-halt` | Lampen, Leitern, Fackeln, Teppiche und Pflanzen ohne Halt |
| `bau-faellt` | Sand oder Kies ohne Block darunter |
| `bau-tuer` | halbe oder zugemauerte Türen |
| `bau-laub` | Laub, das im Spiel zerfällt |
| `bau-raum` | geschlossene Räume ohne Eingang (bei Geheimräumen gewollt) |
| `bau-flach` | grosse kahle Wände ohne Tiefe |
| `bau-dunkel` | Innenböden, auf denen Monster entstehen (nur mit `--light`) |
| `bau-block`, `bau-textur` | unbekannter Block, Block ohne Textur (nur mit `--assets`) |

## Eingaben und Ausgaben

Gelesen werden `.bau`, Struktur-`.nbt`, `.schem` (Sponge, WorldEdit) und Plan-`.json`. Geschrieben werden `.nbt`, `.schem`, `.json`, `.json.gz`, dazu mit `bau model` ein kleines Modell und mit `bau pack` Struktur, Struktur-Satz und Vorlagen-Pool für die Weltgenerierung (Minecraft 1.20.1, mit `--new-folder` ab 1.21).

## Geprüft und nicht geprüft

- 126 Struktur-Dateien aus Minecraft 1.20.1 wurden ohne Fehler gelesen. Die geschriebenen `.nbt` haben dieselben Felder, Typen und dieselbe Datenversion wie Vanilla-Strukturen, die Weltgenerierungs-Dateien denselben Aufbau wie der Plünderer-Aussenposten.
- **Noch nicht im laufenden Spiel getestet:** `/place template` und das Erscheinen in neuen Chunks.
- Der Strukturblock lädt höchstens 48x48x48. Grössere Bauwerke mit `/place template`, im eigenen Mod oder als `.schem` einsetzen.
- Helligkeit und Farben im Bild sind angenähert. Mit `--assets <entpackte Texturen>` werden echte Blocktexturen benutzt.
