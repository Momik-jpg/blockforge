# Nachtbericht 16.12.2026

Was in der Nacht passiert ist, kurz und der Reihe nach. Alles ist committet und auf GitHub (`main`).

## 1. blockforge veröffentlicht

- Öffentlich: https://github.com/Momik-jpg/blockforge, Releases: v0.1.0 und v0.2.0 (siehe unten)
- Lizenz: PolyForm Noncommercial 1.0.0 (`LICENSE.md`). Benutzen und abändern erlaubt, verkaufen nicht. Namensnennung «Andrin Maag (Momik)» Pflicht (`NOTICE`). Im README steht zusätzlich: keine illegalen Zwecke.
- Deine Schul-E-Mail ist aus allen Commits entfernt (ersetzt durch deine GitHub-noreply-Adresse). Die alte Fassung liegt nur noch lokal als Sicherung (`refs/original`), sie wurde nie hochgeladen.
- Der lokale Branch `handy-ansicht` ist nicht veröffentlicht.

## 2. Neu im Texturgenerator

| Neu | Wirkung |
|---|---|
| Fell aus kurzen Strähnen | dunkle Wurzel, helle Spitze, weiche Büschel statt Holzmaserung |
| `style hue <grad>` | Hue-Shifting: Schatten Richtung Rot-Violett/Blau, Lichter Richtung Gelb |
| Gerichtete Kanten | Unterkante dunkler, Oberkante nur leicht heller |
| Weniger eingebacktes Licht oben | Minecraft beleuchtet Oberseiten selbst; vorher leuchteten schmale Oberseiten im Spiel wie Linien |
| Neue Prüfung `joint-flush` | findet gleich breite Teile an gedrehten Gelenken; die erzeugten im Spiel eine feine Linie (so beim Fuchs-Schwanz gefunden) |

Tests: 78 grün. Alle Vorlagen und Beispiele weiterhin ohne Warnung.

Release **v0.2.0** mit all dem: https://github.com/Momik-jpg/blockforge/releases/tag/v0.2.0

## 3. Living Fox (mehrere Runden)

| Runde | Was | Geprüft mit |
|---|---|---|
| 1 | Schwanzansatz dicker, Rahmen am Schwanz weg, Ohren mit Tiefe | Seitenansicht |
| 2 | Schlitzpupillen zur Nase, ruhigere weisse Brust, Strecken-Animation korrigiert | Front, Animationen |
| 3 | Augen ohne Ring, Rückenstrich, breitere Brust, zwei Blätter | alle Ansichten |
| Minecraft 1–4 | lädt ohne Fehler; leuchtende Kantenlinien, Linie am Schwanzansatz und flackernde Ohrteile gefunden und behoben | Ingame-Screenshots |

Aktuelles Ingame-Bild: `examples/umr/living_fox_minecraft.png`. Im UMR-Test-Branch `test/blockforge-test-mob` ist die neue Version committet (`de7a0f2`).

**Noch nicht perfekt (ehrlich):** Von oben bleibt der Fuchs schmal (das ist beim Fuchs so). An den Ohren sieht man im Spiel die orange Aussenkante. Das ist echte Geometrie, kein Fehler, aber Geschmackssache. Das Verhalten des Fuchses im Spiel (Angreifen, Schlafen usw.) ist noch nicht programmiert. Bisher spielen nur idle, walk, attack, hurt und death automatisch.

Animationen: idle, walk, run, sit, sniff, stretch, attack (Mäusesprung), hurt, death, sleep. `check --profile umr`: 0 Fehler, 0 Warnungen.

## 4. Handbuch-Abgleich und Einrichtung

Volle Tabelle: `research_notes/Handbuch-Abgleich.md`.

**Eingerichtet:**
- `find-skills` (Skill-Suche, kostenlos)
- zwei Regeln aus dem Handbuch in deiner globalen CLAUDE.md (erst bestehende Skills suchen; neuen Skill mit/ohne testen)
- Projekt-`CLAUDE.md` für blockforge (Befehle, Regeln), damit neue Sitzungen weniger suchen müssen
- Playwright- und Chrome-DevTools-MCP auf feste Versionen gesetzt (statt `@latest`)
- `settings.json` repariert (fehlendes Komma), kaputten `ruflo`-Server entfernt

**Bewusst weggelassen** (kostet Kontext oder Geld, oder du hast es schon): MCP-Referenzserver, GitHub-MCP (`gh` reicht), Firecrawl/Browser Use, Excalidraw, Penpot.

**Optional, nur bei Bedarf:** Blender-MCP (bei Blender-Arbeit), Three.js-Skills, No AI Slop, Ponytail, Watch (+ FFmpeg). Befehle stehen im Handbuch-Abgleich.

## 5. Was nur du machen kannst (Token sparen)

In der Claude-App unter *Einstellungen → Konnektoren* und *Plugins* abschalten, was du nicht brauchst. Jeder aktive Konnektor kostet in jeder Nachricht Kontext:

- Konnektoren: HubSpot, Intercom, Clay, Bigdata.com, PostHog, Atlassian, Asana, Linear, Wix, Slack, Dropbox, Canva, Mermaid, Three.js-Beispiel; Firecrawl und Perplexity kosten Geld
- Plugins: small-business, bigdata-com, customer-support, marketing, product-management, data, fastly, brightdata, wix, so-me-studio, meshy, cowork-plugin-management; unity/unreal, wenn du nur Minecraft machst; superpowers (doppelt zu deinen lokalen Skills)
- Doppelte: Desktop Commander (2×), Playwright (2×), Notion (2×), Figma (3×), vier Browser-Werkzeuge

Lokale Doppel-Skills habe ich **nicht** entfernt: Im Terminal gibt es die App-Plugins nicht, dort würden sie sonst fehlen.
