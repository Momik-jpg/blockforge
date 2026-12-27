# blockforge mit einer KI verbinden

blockforge läuft als MCP-Server über stdio: `blockforge mcp --root <Ordner>`. Die KI darf nur innerhalb von `--root` lesen und schreiben, und nichts geht ins Internet. Ohne MCP kann jede KI mit Shell-Zugriff die Kommandozeile benutzen (`blockforge spec` zuerst).

Im Folgenden steht `BF` für den Pfad zur Datei, z. B. `C:\Tools\blockforge.exe` oder `/usr/local/bin/blockforge`, und `ROOT` für den Projektordner.

## Claude Code

```powershell
claude mcp add blockforge --scope user -- BF mcp --root ROOT
```

## Claude Desktop

`claude_desktop_config.json` (Einstellungen > Entwickler > Konfiguration bearbeiten):

```json
{ "mcpServers": { "blockforge": { "command": "BF", "args": ["mcp", "--root", "ROOT"] } } }
```

## OpenAI Codex (CLI und App)

`~/.codex/config.toml`:

```toml
[mcp_servers.blockforge]
command = "BF"
args = ["mcp", "--root", "ROOT"]
```

## Cursor

`.cursor/mcp.json` im Projekt oder `~/.cursor/mcp.json`:

```json
{ "mcpServers": { "blockforge": { "command": "BF", "args": ["mcp", "--root", "ROOT"] } } }
```

## Gemini CLI

`~/.gemini/settings.json`:

```json
{ "mcpServers": { "blockforge": { "command": "BF", "args": ["mcp", "--root", "ROOT"] } } }
```

## Google Antigravity

`~/.gemini/config/mcp_config.json` (alle Projekte) oder `.agents/mcp_config.json` im Projektordner:

```json
{ "mcpServers": { "blockforge": { "command": "BF", "args": ["mcp", "--root", "ROOT"] } } }
```

In der IDE: im Agenten-Bereich das Menü «…», dann MCP Servers, Manage MCP Servers, View raw config. ([Anleitung von Google](https://antigravity.google/docs/mcp))

## VS Code (Copilot Chat, Agent-Modus)

`.vscode/mcp.json`:

```json
{ "servers": { "blockforge": { "type": "stdio", "command": "BF", "args": ["mcp", "--root", "ROOT"] } } }
```

## Was die KI bekommt

| Werkzeug | Zweck |
|---|---|
| `syntax` | ganze Anleitung (README) |
| `spec` | Kurzfassung, mit `topic` ein Kapitel (modell, werkstatt, bau, terrain, schleifen, addon, netz) |
| `check` | Prüfer für `.bf`, `.geo.json`, `.bbmodel`, Java-Modelle oder direkt Text |
| `info` | Bones, Würfel, UV, Animationen als JSON |
| `preview` | Bild als PNG (Pose, Animationszeit, UV-Testmuster) |
| `build` | `.geo.json`, `.animation.json`, Textur schreiben, auch direkt in den Mod |
| `werkstatt` | jeder weitere Befehl, mit `steps` mehrere auf einmal (bau, terrain, mesh, icon, hitbox, addon, render, paint, merge, pack, java, convert, edit, optimize, tex, compare, carve, gltf, …) |

Für Agenten, die Skills kennen (Claude, Codex): `skills/blockforge/SKILL.md` in den Skill-Ordner kopieren. Für alle anderen liegt `AGENTS.md` im Repo-Stamm (wird von Codex, Cursor, Copilot, Gemini und Claude gelesen).
