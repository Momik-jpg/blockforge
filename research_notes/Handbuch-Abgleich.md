# Abgleich Claude-Handbuch mit diesem PC

Quelle: `C:\Users\Andrin\Downloads\Claude-Handbuch.docx` (8 Seiten, Kapitel 01–08). Geprüft am 2026-12-16, nur lesend: `~\.claude\skills`, `claude mcp list`, `~\.claude\settings.json`, `~\.claude\CLAUDE.md`, `~\.claude\{commands,output-styles,agents,hooks}`, `~\.claude\plugins`, `~\.agents\skills`, `Get-Command`. Nichts installiert oder geändert.

Befund vorab:
- `commands`, `output-styles`, `agents`, `hooks` gibt es unter `~\.claude` nicht. Das Handbuch empfiehlt aber auch keine davon (ausser dem Skill-Aufruf `/visual-qa`).
- `~\.agents\skills` (Ziel der Vercel-Skills-CLI) existiert, ist aber leer, also wurde `npx skills` noch nie für Claude benutzt. Alle lokalen Skills liegen direkt in `~\.claude\skills`.
- Superpowers, Anthropic-Skills (docx/pdf/pptx/xlsx, algorithmic-art, skill-creator) kommen zusätzlich als Plugins aus Claude Desktop in die Sitzung.
- Im Projekt `blockforge` gibt es keine `CLAUDE.md`, nur `.claude\launch.json`.

| Empfehlung | Was es macht | Handbuch-Stelle (Kapitel/Abschnitt) | Status hier | kostenlos? | braucht Login/Konto? | Empfehlung |
|---|---|---|---|---|---|---|
| Node.js, npx, Claude Code (`node/npx/claude --version`) | Grundlage für Skills-CLI und MCP | 01 Skills, Tools und Konnektoren / In PowerShell einrichten | vorhanden | ja | Claude Code: ja (Anthropic-Konto) | einrichten: ist schon da |
| Vercel Skills CLI (`npx skills`) | Skills suchen, installieren, auflisten | 01 / In PowerShell einrichten; 03 / Gezielt installieren | teilweise (npx da, CLI nie benutzt, `~\.agents\skills` leer) | ja | nein | einrichten: läuft über npx ohne Installation, kostet keine Tokens |
| Find Skills (`vercel-labs/skills`, Skill `find-skills`) | Claude sucht im Katalog passende Skills | 01 / Erster Test; 03 / Suche, Planung und Qualitätskontrolle | fehlt | ja | nein | einrichten: kleiner Skill, wird nur bei Bedarf geladen. Passt zu deiner CLAUDE.md-Regel "zuerst recherchieren" |
| Erster Test `npx skills find threejs` + Prompt "zwei kostenlose Skills für Three.js" | Probelauf von Find Skills | 01 / Erster Test | fehlt (nie gemacht) | ja | nein | einrichten: einmaliger Test nach Find Skills |
| Claude im Browser: Codeausführung an, Skill-Paket hochladen | Skills im Web-Chat nutzen | 01 / Wenn du Claude im Browser verwendest | nicht prüfbar (Web-Einstellung) | ja | ja | weglassen: du arbeitest lokal in Claude Code/Desktop |
| CLAUDE.md-Vorlage "Arbeitsweise für dieses Projekt" | Ziel klären, Quellen prüfen, gesammelt fragen, kostenlose Tools bevorzugen, testen, ehrlich berichten | 02 Vorlage für deine CLAUDE.md | teilweise: global in `~\.claude\CLAUDE.md` fast komplett abgedeckt (Vier Schritte, Kosten, Ehrlichkeit). Es fehlen die Regeln "Find Skills nutzen, max. 3 Lösungen vergleichen" und "Skill Creator mit/ohne-Skill-Test". Projekt-CLAUDE.md für blockforge fehlt | ja | nein | teilweise einrichten: nur die 2 fehlenden Regeln global ergänzen. Nicht doppelt in jedes Projekt kopieren, jede Zeile kostet in jeder Sitzung Kontext |
| Skill Creator (`anthropics/skills`) | Eigene Skills bauen und mit Testfällen messen | 03 / Suche, Planung…; 02 Vorlage | vorhanden (Plugin `claude-plugins-official/skill-creator` + `anthropic-skills:skill-creator`, dazu `writing-skills`) | ja | nein | einrichten: ist schon da |
| Superpowers (`obra/superpowers`) | Planung, Worktrees, TDD, Debugging, Reviews, Abschlussprüfung | 03 / Suche, Planung… | vorhanden (lokale Skills `brainstorming`, `writing-plans`, `systematic-debugging` usw. + Plugin `superpowers:*`) | ja | nein | einrichten: ist da. Aber doppelt vorhanden (lokal + Plugin), eine Kopie kann weg, das spart Skill-Liste im Kontext |
| Anthropic Skills: Frontend Design, Canvas Design, Theme Factory, MCP Builder | Design- und Entwickler-Skills | 03 / Suche, Planung… | vorhanden (lokal) | ja | nein | einrichten: ist schon da |
| Anthropic Skills: Algorithmic Art, PDF, DOCX, XLSX, PPTX | Generative Kunst, Office-Dateien | 03 / Suche, Planung… | vorhanden (Plugin `anthropic-skills:*`) | ja (Einzellizenzen beachten) | nein | einrichten: ist schon da |
| Anthropic Skills: Brand Guidelines | Markenrichtlinien | 03 / Suche, Planung… | teilweise (eigene Skills `brand-guideline`, `branding`) | ja | nein | weglassen: Ersatz vorhanden |
| Anthropic Skills: Webapp Testing | Web-App mit Playwright testen | 03 / Suche, Planung… | fehlt (Ersatz: Playwright MCP, `agent-browser`, `browser-testing-with-devtools`) | ja | nein | weglassen: wäre doppelt zu den Browser-Werkzeugen |
| Vercel Agent Skills (`vercel-labs/agent-skills`) | React, Komponenten, Webdesign prüfen | 03 / Spezialisierte Sammlungen | vorhanden (`vercel-react-best-practices`, `vercel-composition-patterns`, `vercel-react-view-transitions`) | ja | nein | einrichten: ist schon da |
| Three.js Skills (`CloudAI-X/threejs-skills`) | Kameras, Materialien, Licht, Shader, Animation | 03 / Spezialisierte Sammlungen | fehlt (nur `algorithmic-art-debugging` streift Three.js) | ja | nein | einrichten, falls Three.js-Projekte anstehen: wird nur bei Bedarf geladen. Sonst weglassen |
| Supabase Skills (`supabase/agent-skills`) | SQL, Postgres-Datenmodelle | 03 / Spezialisierte Sammlungen; Gezielt installieren | vorhanden (`supabase`, `supabase-postgres-best-practices`) | ja | nein | einrichten: ist schon da |
| Expo Skills (`expo/skills`) | React Native, mobile UI | 03 / Spezialisierte Sammlungen | teilweise (`react-native-best-practices`) | ja | nein | weglassen: nur bei echtem Expo-Projekt nachrüsten |
| Kotlin Skills (`Kotlin/kotlin-agent-skills`) | Kotlin-Projekte | 03 / Spezialisierte Sammlungen | teilweise (Android-Skills `android-cli`, `edge-to-edge`, `navigation-3` usw.) | ja | nein | weglassen: Android-Abdeckung reicht. Nur bei reinem Kotlin/Minecraft-Kotlin nachrüsten |
| .NET Skills (`dotnet/skills`) | C# und .NET | 03 / Spezialisierte Sammlungen | fehlt (`dotnet` CLI ist installiert) | ja | nein | weglassen: kein .NET-Projekt erkennbar |
| Hugging Face Skills (`huggingface/skills`) | Datensätze, Modelle | 03 / Spezialisierte Sammlungen | fehlt | Skill ja, Cloud-Jobs kosten | für Hub/Jobs ja | weglassen: Kostenrisiko, kein Bedarf |
| Sentry Skills (`getsentry/skills`) | Codequalität, Abläufe | 03 / Spezialisierte Sammlungen | fehlt | ja | teils (Sentry-Konto) | weglassen: kein Sentry im Einsatz |
| OpenAI Skills (`openai/skills`) | Weitere Beispiele | 03 / Spezialisierte Sammlungen | fehlt | ja | nein | weglassen: für Codex gedacht, Kompatibilität unsicher |
| Watch (`psabbagh/watch-skill`) | Analysiert Videobilder und Sprache | 04 Die Skills aus deinen Screenshots | fehlt (ffmpeg fehlt auch) | Skill ja; Transkription evtl. API | unklar, vor Installation prüfen | testweise einrichten, falls du Blender-Tutorials auswerten willst: Videobilder sind teuer im Kontext, also nur gezielt aufrufen |
| Caveman (`JuliusBrussee/caveman`) | Kürzt Antworten stark (~75 % weniger Tokens) | 04 Die Skills aus deinen Screenshots | vorhanden (`~\.claude\skills\caveman`) | ja | nein | einrichten: ist da. Nur bei Bedarf aktivieren, prüfen, ob Pfade/Fehler vollständig bleiben |
| Ponytail (`KrishP147/skills`, Ordner `ponytail`) | Bevorzugt kleine, minimale Änderungen | 04 Die Skills aus deinen Screenshots | fehlt (ähnlich: `incremental-implementation`, `code-simplification`) | ja | nein | weglassen oder nur testen: Überschneidung mit vorhandenen Skills. Ein Git-Diff-Vergleich würde zeigen, ob es etwas bringt |
| No AI Slop (`nobodyscode/noaislop`) | Überarbeitet Texte gegen KI-Floskeln | 04 Die Skills aus deinen Screenshots | fehlt (ähnlich: `vale-writing` MCP, `german-umlauts`) | ja | nein | testweise einrichten: kleiner Text-Skill, prüfen, ob dein Ton und Schweizer Schreibweise bleiben |
| HTML PPT, "px…" | unbekannt | 04 / Hinweis | nicht zuordenbar | unklar | unklar | weglassen: Quelle unklar |
| Vier Schritte (Ziel, Recherche, Interview, Beispiele) | Arbeitsweise für Aufträge | 04 / Vier Schritte für bessere Aufträge | vorhanden (`~\.claude\CLAUDE.md` + Memory `vier-schritte-arbeitsweise.md`) | ja | nein | einrichten: ist schon da |
| Prompt-Muster Referenzbild (Dinosaurier/Blender) | Referenz gezielt beschreiben, Graumodell zuerst, 3 Ansichten | 04 / Beispiel für deine Dinosaurier-Referenz | Gewohnheit, nicht installierbar | ja | nein | übernehmen als Gewohnheit, kein Setup nötig |
| Playwright MCP | Klickwege, Formulare, Bildschirmgrössen testen | 05 Konnektoren und MCP-Server / Lokale Werkzeuge + Claude Code unter Windows | vorhanden (`playwright`, ausserdem Plugin-Variante) | ja | nein | einrichten: ist da. Laut Handbuch `@latest` durch feste Version ersetzen. Plugin-Duplikat abschalten spart Tool-Liste |
| Chrome DevTools MCP | Ladezeiten, ruckelnde Frames | 05 / Lokale Werkzeuge | vorhanden (`chrome-devtools`) | ja | nein | einrichten: ist schon da |
| Blender MCP (`ahujasid/blender-mcp`) | Blender-Szenen per Claude bearbeiten | 05 / Lokale Werkzeuge | fehlt (Blender 5.2 und `uvx` sind installiert) | ja | nein | einrichten, wenn Blender-Arbeit ansteht: führt Python in Blender aus, nur in Projektkopie. Viele Tools, Kontextkosten nur, solange es aktiv ist |
| Penpot MCP | Design und Umsetzung abgleichen | 05 / Lokale Werkzeuge | fehlt (Penpot nicht installiert) | ja (Open Source) | ja (Penpot-Konto oder Self-Hosting) | weglassen: Figma-MCP ist schon verbunden |
| Serena | Definitionen und Verweise im Code finden | 05 / Lokale Werkzeuge | vorhanden (`serena`) | ja | nein | einrichten: ist schon da |
| MCP-Referenzserver Filesystem, Git, Memory, Fetch, Time, Sequential Thinking | Basiswerkzeuge | 05 / Lokale Werkzeuge | fehlt (Ersatz: eingebaute Read/Write, `git`-CLI, WebFetch, Desktop Commander, Auto-Memory) | ja | nein | weglassen: Claude Code kann das bereits eingebaut. Jeder Server kostet Tool-Definitionen im Kontext |
| Claude Desktop: lokale Erweiterungen | Lokale MCP-Server in Desktop | 05 / Desktop und Browser | vorhanden (Windows-MCP, Desktop Commander, Control Chrome in der Sitzung) | ja | nein | einrichten: ist schon da |
| Remote-Konnektoren | Cloud-Dienste in Claude | 05 / Desktop und Browser; 06 | vorhanden (über 30 claude.ai-Konnektoren) | teils | ja | prüfen: sehr viele aktiv, nicht genutzte abschalten spart Kontext |
| Claude Marketplace / Offizielle Plugin-Sammlung | Katalog für Plugins und Konnektoren | 06 Dienste, Kosten und Rechte | vorhanden (Marketplace `claude-plugins-official` eingetragen) | ja | ja für Konnektoren | einrichten: ist schon da |
| MCP Registry | Weitere MCP-Server suchen | 06 Dienste, Kosten und Rechte | vorhanden (`mcp-registry`-Tool in der Sitzung) | ja | nein | einrichten: ist schon da |
| Skills-Verzeichnis (skills.sh) | Skills nach Aufgabe suchen | 06 Dienste, Kosten und Rechte | Webseite, kein Setup (Find Skills nutzt es) | ja | nein | übernehmen über Find Skills |
| GitHub MCP | Issues und Pull Requests | 06 / Code und Dokumentation | fehlt; `gh` CLI vorhanden und erlaubt | ja | ja (GitHub) | weglassen: Handbuch sagt selbst, `gh` genügt oft. Spart Kontext |
| Context7 | Aktuelle Bibliotheksdoku | 06 / Code und Dokumentation | vorhanden (`context7` + Skill `context7-mcp`) | ja | nein (Gratisstufe) | einrichten: ist schon da |
| Microsoft Learn MCP | Microsoft-Doku | 06 / Code und Dokumentation | vorhanden (claude.ai-Konnektor) | ja | nein | einrichten: ist schon da |
| Vercel / Netlify / Cloudflare / Sentry / Grafana | Hosting und Fehlerberichte | 06 / Hosting und Fehlerberichte | Vercel vorhanden, Rest fehlt | Konto-Gratisstufen | ja | weglassen: nur bei konkretem Projekt mit Lesezugriff nachrüsten |
| Figma, Canva | Design | 06 / Design und Recherche | vorhanden (verbunden) | teils | ja | einrichten: ist schon da |
| Miro, FreeCAD | Whiteboard, CAD | 06 / Design und Recherche | fehlt | Miro Konto; FreeCAD ja | Miro ja, FreeCAD nein | weglassen: kein Bedarf erkennbar |
| Excalidraw | Diagramme | 06 / Design und Recherche | fehlt (bewusst) | ja | nein | weglassen: laut deiner CLAUDE.md deaktiviert lassen |
| Firecrawl, Browser Use | Web-Scraping, Browser-Agent | 06 / Design und Recherche | Firecrawl verbunden; Browser Use fehlt | nein (metered) | ja | weglassen: laut CLAUDE.md nicht standardmässig verwenden. Firecrawl-Konnektor ggf. abschalten |
| Supabase, PostgreSQL, MongoDB, Redis, Neon, Firebase, Convex | Datenbank-MCPs | 06 / Datenbanken | Supabase nur als Skill; MCPs fehlen | teils | ja (ausser lokal Postgres) | weglassen: lokale Testdatenbank zuerst, MCP erst bei Projektbedarf |
| Google Drive, Gmail, Calendar, Notion, Slack, Linear, Jira, Confluence, Asana, HubSpot | Teamarbeit | 06 / Teamarbeit | vorhanden (alle verbunden) | teils | ja | prüfen: nur benötigte Bereiche freigeben, Rest abschalten |
| Trello | Teamarbeit | 06 / Teamarbeit | fehlt | teils | ja | weglassen |
| Ollama + `ollama launch claude` | Claude Code mit lokalem Modell statt Anthropic | 06 / Was bleibt kostenlos? | fehlt (Ollama nicht installiert) | ja | nein | weglassen bzw. optional: ersetzt das Anthropic-Modell, deutlich schwächer. Lohnt nur als Offline-Notlösung (RX 7800 XT laut Handbuch unterstützt) |
| Claude-Tarif-Hinweis | Claude Code nicht im Free-Tarif | 06 / Was bleibt kostenlos? | Info, kein Setup | – | ja | Info |
| Lokale Programme: Blender, Git, SQLite | Ohne API-Gebühr | 06 / Was bleibt kostenlos? | Blender 5.2 und Git vorhanden; `sqlite3` fehlt | ja | nein | SQLite-CLI einrichten nur bei Bedarf (z. B. AgentLanes) |
| Werkzeuge nach Fachbereich (Bild, 3D, Animation, Web, Tests, Performance, Backend, Apps, KI, Server) | Programme und Bibliotheken für Projekte | 07 Werkzeuge nach Fachbereich | teilweise: vorhanden u. a. Blockbench, Java, dotnet, Flutter, Jupyter, Docker, kubectl, WSL, Bun, Biome, restic, uv; fehlen u. a. ImageMagick, FFmpeg, GIMP, Krita, Inkscape, pnpm, Deno, ESLint/Prettier global, gltf-transform, hyperfine, k6, adb, Gradle global | meist ja | meist nein | weglassen als Paket: das ist eine Bibliotheksliste, keine Claude-Erweiterung. Nur projektweise installieren. FFmpeg einrichten, falls Watch genutzt wird |
| Eigener Skill `visual-qa` (`.claude/skills/visual-qa/SKILL.md`, Aufruf `/visual-qa`) | Layout, Bedienung, Animation in 3 Viewports prüfen | 08 Eigene Skills praktisch testen / Beispiel für Nexus und Momik | teilweise (ähnlich: `browser-testing-with-devtools`, `umr-visual-release-qa`) | ja | nein | einrichten pro Webprojekt: wenige Zeilen, kostet erst beim Aufruf Kontext, macht Viewport-Checks wiederholbar |
| Skill-Idee UMR/Minecraft (Knochenbaum Blockbench/GeckoLib) | Rig-Prüfung: Arm hebt nicht den Rumpf | 08 / Weitere Ideen | teilweise (`umr-rig-animation`, `minecraft-geckolib-curios-blockbench`) | ja | nein | ergänzen statt neu: Erfolgskriterium in `umr-rig-animation` aufnehmen |
| Skill-Ideen AgentLanes, BPLens, LoreScope | Projektspezifische Prüfungen | 08 / Weitere Ideen | fehlt | ja | nein | weglassen bis das Projekt aktiv ist |
| Auswertung mit/ohne Skill | Gleiche Aufgabe am gleichen Stand vergleichen | 08 / Auswertung | Gewohnheit, teilweise in CLAUDE.md (Verifikation) | ja | nein | übernehmen als Regel (siehe CLAUDE.md-Zeile) |

## Installationsbefehle für "fehlt" + kostenlos + ohne Login

Vor jeder Installation Quelle und Skripte prüfen (`--list` zeigt Inhalt ohne zu installieren). `-g` = global für alle Projekte.

```powershell
# Find Skills
npx skills add vercel-labs/skills --skill find-skills -a claude-code -g
npx skills list -g
npx skills find threejs          # erster Test

# Three.js Skills (nur bei Bedarf)
npx skills add CloudAI-X/threejs-skills --list
npx skills add CloudAI-X/threejs-skills -a claude-code -g

# Ponytail / No AI Slop / Watch (testweise)
npx skills add KrishP147/skills --skill ponytail -a claude-code -g
npx skills add nobodyscode/noaislop --list
npx skills add psabbagh/watch-skill --list
winget install Gyan.FFmpeg       # vermutlich Voraussetzung für Watch

# Blender MCP (Server + Addon in Blender)
claude mcp add blender -- uvx blender-mcp
# danach addon.py aus github.com/ahujasid/blender-mcp in Blender installieren und im N-Panel "Connect" klicken

# Eigener Skill visual-qa: Datei anlegen
# <Projekt>\.claude\skills\visual-qa\SKILL.md  (Inhalt aus Handbuch Kapitel 08)

# Optional
winget install SQLite.SQLite
winget install Ollama.Ollama ; ollama launch claude
```
