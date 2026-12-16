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

Über MCP (`blockforge mcp --root <ordner>`) gibt es dieselben Schritte als Werkzeuge: `syntax` (mit `topic` nur ein Kapitel), `template`, `check`, `info`, `preview`, `build`.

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
