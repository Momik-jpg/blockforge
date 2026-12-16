# Tool-Studie 2026: Was sechs IT-Rollen wirklich brauchen

Im Dezember 2026 teilen sich alle sechs untersuchten IT-Rollen einen kleinen gemeinsamen Kern: **Git mit GitHub, VS Code, ein Terminal, Docker und mindestens ein KI-Coding-Assistent**. Rollenspezifisch kommt jeweils ein klarer Standard dazu. Designer arbeiten in **Figma** (82,6 % wöchentliche Nutzung, UX Tools Spring 2026). Web-Entwickler arbeiten mit **TypeScript, React, Vite und Node.js**. Datenbank-Entwickler arbeiten mit **SQL und PostgreSQL** (57,9 %, Stack Overflow 2026). Mobile-Entwickler arbeiten mit **Android Studio/Kotlin bzw. Xcode 26/Swift**, die von den Store-Regeln faktisch vorgeschrieben sind. Für Backend, Desktop, Games und DevOps ist das Bild fragmentierter: Kein Backend-Framework liegt über rund 20 %, bei den Game-Engines teilen sich **Unreal, Unity und Eigen-Engines** den Markt, und im Bereich Cloud führt **AWS** mit 41,8 %. Die grösste Verschiebung seit 2025 ist die KI: **66 % der Befragten von Stack Overflow 2026 nutzen Coding-Agents**, und Claude Code liegt dort vor GitHub Copilot. Dem Output vertrauen die meisten aber nur, wenn sie ihn leicht prüfen können. Die Zahlen stammen überwiegend aus Primärquellen (Stack Overflow, UX Tools, State of JS, W3Techs, GDC, CNCF, Postman). Einige wichtige Werte (JetBrains 2026, DB-Engines, GDC November 2026) sind nur über Sekundärquellen belegt und entsprechend markiert. Für Datenbank-GUIs, Mobile-CI/CD, Testing-Tools und Desktop-Frameworks gibt es keine belastbaren Nutzungszahlen. Diese Studie zeigt deshalb, was verbreitet und gut begründet ist. Eine 100-%-Wahrheit über das, was man «braucht», kann sie nicht liefern.

## Überblick: sechs Rollen, ein gemeinsamer Kern

Die folgende Tabelle fasst die Pflicht-Tools pro Rolle zusammen. Details, Zahlen und Alternativen stehen in den Rollenkapiteln.

| Rolle | Kern-Tools (Pflicht / Standard) | Leitzahl |
|---|---|---|
| (1) Informatiker allgemein | Git + GitHub, VS Code, Terminal (Bash/PowerShell), Docker, KI-Assistent (Claude Code / GitHub Copilot), Paketmanager (npm/pip) | VS Code 70,9 % (SO 2026) |
| (2) Designer UI/UX | Figma (inkl. Prototyping, Dev Mode), FigJam, KI-Assistent (Claude/ChatGPT), Accessibility-Plugin (Stark o. ä.) | Figma 82,6 % wöchentlich (UX Tools 2026) |
| (3) Applikationsentwickler Web | VS Code, TypeScript, Node.js, npm/pnpm, React, Vite, Browser-DevTools, Git/GitHub | React 41,5 %, Vite 28,1 % (SO 2026) |
| (4) Applikationsentwickler Datenbanken | SQL, PostgreSQL, SQLite, DB-GUI (DBeaver/DataGrip/pgAdmin), Migrations-Tool/ORM, Docker | PostgreSQL 57,9 % (SO 2026) |
| (5) Applikationsentwickler Mobile | Android Studio + Kotlin + Jetpack Compose; Xcode 26 + Swift + SwiftUI; *oder* Flutter bzw. React Native/Expo; Play Console, App Store Connect/TestFlight | Xcode 26 Pflicht seit 28.04.2026; API 36 Pflicht seit 31.08.2026 |
| (6a) Backend/API | Ein Framework (ASP.NET Core, FastAPI, Express, Spring Boot), Postman, OpenAPI/REST, Docker, PostgreSQL, CI (GitHub Actions) | ASP.NET Core 19,9 %, Postman 32,6 % (SO 2026) |
| (6b) Desktop | Visual Studio + .NET (WPF/WinUI/MAUI/Avalonia) *oder* Electron/Tauri *oder* Qt | Visual Studio 27,6 % (SO 2026) |
| (6c) Games | Unreal *oder* Unity *oder* Godot, Visual Studio/Rider, Blender | Unreal 35 %, Unity 28 % (GDC Nov. 2026, sekundär) |
| (6d) DevOps/Cloud | Docker, Kubernetes, AWS/Azure/GCP, Terraform, GitHub Actions, Linux/Bash, Monitoring (Grafana) | Docker 59,1 %, AWS 41,8 % (SO 2026) |

## Methodik: Was die Zahlen leisten und was nicht

### Verwendete Quellen

Die wichtigste Primärquelle ist der **Stack Overflow Developer Survey 2026**. Er wurde am 6. Oktober 2026 veröffentlicht und hat **30'903 gültige Antworten aus 169 Ländern** ([SO Blog](https://stackoverflow.blog/2026/10/06/the-results-of-the-2026-developer-survey-are-here/); [SO 2026 Technology](https://survey.stackoverflow.co/2026/technology)). Jede Frage hat dort aber eine eigene, deutlich kleinere Basis von meist **rund 10'000 bis 14'000 Antwortenden**. 2025 waren es 24'000 bis 33'000 ([SO 2025 Technology](https://survey.stackoverflow.co/2025/technology)). Veränderungen von wenigen Prozentpunkten zwischen 2025 und 2026 sind deshalb mit Vorsicht zu lesen. Der Rückgang von Docker von 71,1 % auf 59,1 % geht zum Beispiel vermutlich teilweise auf eine geänderte Frage oder Basis zurück. Ob es ein echter Rückgang ist, ist unklar.

Dazu kommen rollenspezifische Primärquellen:

- **Design:** UX Tools «2024 Design Tools Survey» (n = 2'220, erhoben Nov. 2024 bis Jan. 2025, misst Marktanteile) und «State of Prototyping Spring 2026» (n = 1'478, erhoben März/April 2026, misst wöchentliche Nutzung). Beide Ausgaben messen Unterschiedliches und sind nicht direkt vergleichbar.
- **Web:** State of JavaScript 2025 (13'002 Antworten, erhoben Sept. bis Nov. 2025, veröffentlicht Feb. 2026; eine Ausgabe 2026 war am 15.12.2026 noch nicht erschienen), State of CSS 2025 und W3Techs (Live-Daten vom 15.12.2026).
- **Games:** GDC State of the Game Industry (Januar 2026 primär, November 2026 nur über AUTOMATON).
- **Cloud-native:** CNCF Annual Survey 2025 (n = 628).
- **APIs:** Postman State of the API 2025 (über 5'700 Antwortende).
- **Herstellerquellen:** Prisma, JetBrains State of GameDev 2025 und State of Kotlin 2026. Diese Quellen sind interessengeleitet.

### Kennzeichnung der Belege

In den Tabellen gilt diese Legende:

- **[P]** Primärquelle, direkt eingesehen.
- **[S]** Sekundärquelle, zum Beispiel ein Bericht über eine Umfrage, deren Original nicht abrufbar war.
- **[U]** Unbestätigt oder widersprüchlich.
- **[E]** Fachliche Einschätzung ohne Umfragezahl.

Drei wichtige Einschränkungen betreffen die Sekundär- und Herstellerquellen:

- Die JetBrains-Blogseiten lieferten HTTP 403. Die JetBrains-2026-KI-Zahlen stammen deshalb nur aus [GIGAZINE](https://www.gigazine.net/gsc_news/en/20260824-ai-coding-agent-adoption-trends/) [S].
- db-engines.com war wegen eines TLS-Fehlers nicht abrufbar. Das DB-Engines-Ranking stammt aus einer Drittzusammenfassung [U].
- Die Herstellerzahlen von Prisma, JetBrains GameDev und Kotlin sind interessengeleitet.

### Grenzen der Methode

Alle Umfragen sind selbstselektiert. State of JS erreicht zum Beispiel ein JavaScript-affines Publikum, dessen Prozentwerte nicht mit denen von Stack Overflow verglichen werden dürfen. Vor allem misst Verbreitung nicht Notwendigkeit. Die Einteilung in «Pflicht / Standard», «Sehr empfohlen» und «Je nach Projekt» ist eine **begründete Einschätzung** auf Basis von Nutzungszahlen, Zufriedenheitswerten und harten Vorgaben wie Store-Regeln. Sie ist keine gemessene Grösse.

## (1) Informatiker allgemein: Git, VS Code und KI bilden den Sockel

Den rollenübergreifenden Kern definieren drei Fakten:

- **VS Code** ist mit 70,9 % das mit Abstand meistgenutzte Werkzeug (SO 2026, n = 13'193).
- **GitHub** nutzen 81,1 % zur Zusammenarbeit (SO 2025, n = 30'065). GitHub zählte Ende 2025 über **180 Millionen Entwickler** ([Octoverse 2025](https://blog.github.com/news-insights/octoverse/octoverse-a-new-developer-joins-github-every-second-as-ai-leads-typescript-to-1/)).
- **KI-Agenten** sind Alltag: 66 % nutzen Coding-Agents, und 73 % der Nutzer von Coding-Assistenten verwenden sie täglich ([SO Blog 2026](https://stackoverflow.blog/2026/10/06/the-results-of-the-2026-developer-survey-are-here/)).

Das Vertrauen bleibt bedingt. 48 % vertrauen KI nur, wenn die Antwort leicht prüfbar ist, und 93 % wollen Quellenangaben ([SO 2026 AI](https://survey.stackoverflow.co/2026/ai)). Die Fähigkeit, KI-Output zu prüfen, gehört also zum Werkzeugkasten. Drei unabhängige Umfragen (SO 2026, JetBrains 2026 [S], Pragmatic Engineer 2026) sehen **Claude Code vor GitHub Copilot**. In Grossunternehmen mit über 10'000 Mitarbeitenden bleibt Copilot laut Pragmatic Engineer aber führend (56 %).

### Pflicht / Standard

| Tool | Zweck | Beleg |
|---|---|---|
| Git | Versionsverwaltung | De-facto-Standard, alle grossen Plattformen sind Git-basiert. Keine aktuelle Prozentzahl gefunden [E] |
| GitHub | Code-Hosting, Pull Requests, Issues, Actions | 81,1 % (SO 2025, n = 30'065) [P] ([SO 2025](https://survey.stackoverflow.co/2025/technology)); >180 Mio. Entwickler (Octoverse 2025) [P] ([Octoverse](https://blog.github.com/news-insights/octoverse/octoverse-a-new-developer-joins-github-every-second-as-ai-leads-typescript-to-1/)) |
| VS Code | Universeller Editor/IDE | 70,9 % (SO 2026, n = 13'193); 2025: 75,9 % [P] ([SO 2026 Data](https://survey.stackoverflow.co/2026/technology/data)) |
| Terminal/Shell (Bash, PowerShell) | Automatisierung, Git, Builds, Agents | Bash/Shell 51,3 %, PowerShell 24,6 % (SO 2026, Sprachenfrage, n = 14'099) [P] ([SO 2026](https://survey.stackoverflow.co/2026/technology)) |
| Docker / Docker Compose | Reproduzierbare Umgebungen, lokale Datenbanken | 59,1 % (SO 2026, n = 10'889); 2025: 71,1 % [P] ([SO 2026 Data](https://survey.stackoverflow.co/2026/technology/data)) |
| KI-Coding-Agent (Claude Code oder GitHub Copilot) | Code schreiben, debuggen, erklären | 66 % nutzen Coding-Agents (SO 2026); unter Agent-Nutzern Claude Code 66 %, Copilot 59 % (Basis nicht angegeben) [P] ([SO 2026 AI](https://survey.stackoverflow.co/2026/ai)); JetBrains 2026: 68 % täglich, >15'000 Profis [S] ([GIGAZINE](https://www.gigazine.net/gsc_news/en/20260824-ai-coding-agent-adoption-trends/)) |
| Paketmanager der eigenen Sprache (npm, pip …) | Abhängigkeiten verwalten | npm 54,6 %, pip 42,1 % (SO 2026) [P] ([SO 2026 Data](https://survey.stackoverflow.co/2026/technology/data)) |

### Sehr empfohlen

| Tool | Zweck | Beleg |
|---|---|---|
| Visual Studio / IntelliJ IDEA (bzw. JetBrains-IDE der Sprache) | Vollwertige IDE für .NET bzw. JVM | Visual Studio 27,6 %, IntelliJ IDEA 24,3 %, PyCharm 13,5 % (SO 2026) [P] ([SO 2026 Data](https://survey.stackoverflow.co/2026/technology/data)) |
| Vim / Neovim (Grundkenntnisse) | Editieren im Terminal und auf Servern | Vim 27,2 %, Neovim 14,7 % (SO 2026) [P] |
| LLM-Chat (Claude, ChatGPT, Gemini) | Recherche, Erklärungen, Entwürfe | Anbieter genutzt: Anthropic 74,6 %, OpenAI 74,3 %, Google 54,5 % (SO 2026, n = 11'895) [P] ([SO 2026](https://survey.stackoverflow.co/2026/technology)) |
| Jira | Tickets, Sprints | 46,4 % (SO 2025) [P] ([SO 2025](https://survey.stackoverflow.co/2025/technology)) |
| Confluence / Markdown-Doku | Dokumentation, Wissensmanagement | Confluence 55,2 % in der Frage zu Wissensmanagement (SO 2026, n = 9'142) [P]; Markdown-Dateien 34,8 % (SO 2025) [P] |
| Cloud-Grundkenntnisse (AWS) | Deployment, Hosting | AWS 41,8 % (SO 2026) [P] ([SO 2026 Data](https://survey.stackoverflow.co/2026/technology/data)) |

### Je nach Projekt / Alternativen

| Tool | Zweck | Beleg |
|---|---|---|
| Cursor | KI-natives Editor-Fork von VS Code | 14,9 % (SO 2026), 2025: 17,9 % [P] |
| Zed | Schneller, KI-fähiger Editor | 11,4 % (SO 2026) [P] |
| OpenAI Codex | Coding-Agent | ca. 16 % Nutzung am Arbeitsplatz (JetBrains 2026) [S] |
| GitLab / Azure DevOps | Alternatives Hosting inkl. CI | GitLab 35,6 %, Azure DevOps 16,6 % (SO 2025) [P] |
| Notion / Obsidian | Notizen, Team-Wiki | Notion 18,6 % (SO 2026, Wissensmanagement); Obsidian 16,1 % (SO 2025) [P] |
| Kubernetes | Container-Orchestrierung | 26,0 % (SO 2026) [P] |
| Slack / Microsoft Teams | Team-Chat | Keine verifizierte Zahl für Arbeitsplatz-Chat. Discord 38,9 % und öffentliches Slack 15,7 % (SO 2025) messen nur Community-Plattformen [P, nicht vergleichbar] |
| Miro | Whiteboard | 14,3 % (SO 2025) [P] |

**Minimal-Setup für Einsteiger:** VS Code, Git mit einem GitHub-Konto, ein Terminal (Bash bzw. PowerShell/Windows Terminal) und ein KI-Assistent (Claude Code oder GitHub Copilot, beide gratis oder günstig im Einstieg; Preise nicht geprüft). Dazu kommt Docker Desktop, sobald die erste Datenbank oder ein Server lokal laufen soll. Die Sprache bestimmt den Paketmanager: npm für JavaScript, pip für Python.

## (2) Designer UI/UX: Figma ist gesetzt, KI rückt auf Platz zwei

Figma ist so dominant, dass sich eine Tool-Wahl kaum mehr stellt. Der Wert ist über zwei Umfragegenerationen stabil: **82,3 % Marktanteil** im UI-Design (UX Tools 2024, n = 2'220) und **82,6 % wöchentliche Nutzung** (UX Tools Spring 2026, n = 1'478) ([UX Tools Trends](https://uxtools.co/survey/interface-design/trends); [UX Tools Spring 2026](https://survey.uxtools.co/spring-2026)). Das Verhältnis zu Sketch beträgt 46:1. Bemerkenswerter ist, was nach Figma kommt: keine Design-App, sondern **allgemeine KI**. Wöchentlich nutzen Designer Claude (50,8 %), ChatGPT (48,2 %), Claude Code (38,4 %), Figma Make (34,8 %) und Gemini (32,3 %). 71,1 % geben an, KI sei in den letzten sechs Monaten neu dazugekommen oder zentral geworden ([UX Tools Spring 2026](https://survey.uxtools.co/spring-2026)).

Die Grenze zum Code verschwimmt. Laut Figmas eigenem AI-Report 2026 arbeiten **41 % der Designer in der Entwicklung mit**, gegenüber rund 21 % zwei Jahre zuvor ([Figma AI Report 2026](https://www.figma.com/blog/2026-ai-report/)). Bei Design Engineers verbringen 80,9 % mindestens die Hälfte der Bauzeit mit KI-generiertem Code (UX Tools 2026). **Adobe XD** ist kein Kandidat mehr: Es ist seit 2023 im Wartungsmodus und bekommt keine neuen Features ([Adobe Community](https://community.adobe.com/t5/adobe-xd-discussions/xd-is-in-maintenance-mode-does-that-mean-adobe-is-discontinuing-the-app/m-p/14668486)). Nur 1,4 % nutzten es noch ([UX Tools Overview](https://www.uxtools.co/survey/interface-design/overview)). Ein formelles End-of-Life wurde nicht gefunden.

### Pflicht / Standard

| Tool | Zweck | Beleg |
|---|---|---|
| Figma (inkl. Prototyping, Dev Mode, Variables) | UI-Design, Design-Systeme, Prototypen, Handoff | 82,3 % Marktanteil (UX Tools 2024) [P]; 82,6 % wöchentlich (Spring 2026) [P]; 71,4 % für einfaches Prototyping [S] ([LogRocket](https://blog.logrocket.com/ux-design/surprises-trends-from-this-years-design-tools-survey-results/)) |
| FigJam | Whiteboard, Workshops, User Flows | 34,0 % wöchentlich (Spring 2026) [P] |
| KI-Assistent (Claude oder ChatGPT) | Texte, Recherche-Synthese, Ideen, Code-Prototypen | Claude 50,8 %, ChatGPT 48,2 % wöchentlich (Spring 2026) [P] |
| Accessibility-Plugin (z. B. Stark) | Kontrast, Sehschwäche-Simulation, Fokus-Reihenfolge, Touch-Targets | Funktionsumfang belegt, Gratis-Plan mit Contrast Checker ([Stark](https://www.getstark.co/figma)); keine Nutzungszahl [E] |

### Sehr empfohlen

| Tool | Zweck | Beleg |
|---|---|---|
| Figma Make | KI-Prototypen und Code direkt aus Figma | 34,8 % wöchentlich (Spring 2026) [P]; WAU +70 % pro Quartal [S] |
| Claude Code / Vibe-Coding-Tool | Interaktive Prototypen, eigene Tools | Claude Code 38,4 % wöchentlich (Spring 2026) [P]; 59,1 % haben schon ein eigenes KI-Tool gebaut [P] |
| Gemini | Alternative KI | 32,3 % wöchentlich (Spring 2026) [P] |
| Kommunikation/Doku (Slack, Notion, Google Meet) | Zusammenarbeit mit Produkt und Entwicklung | Slack 32,7 %, Google Meet 24,8 %, Notion 24,5 % wöchentlich (Spring 2026) [P] |
| Affinity (Canva) | Vektor-, Foto- und Layout-Arbeit, gratis | Seit 30.10.2025 eine Gratis-App für Mac/Windows; KI-Funktionen nur mit Canva Premium ([Canva Newsroom](https://canva.com/newsroom/news/all-new-affinity)); keine Designer-Umfragezahl [E] |
| Design-System-/Token-Werkzeuge | Konsistenz Design zu Code | 40,2 % nennen Design-Systeme & Tokens als Top-3-Investition (Spring 2026) [P]; 46,3 % sehen deutliche Abweichungen zwischen System und Produkt [S] |

### Je nach Projekt / Alternativen

| Tool | Zweck | Beleg |
|---|---|---|
| Miro | Whiteboard, eher bei Führungskräften | Von 19,9 % der Leads bevorzugt (UX Tools, publ. 2025) [S] |
| Framer | Websites/Portfolios mit Interaktion | Zufriedenheit 4,50/5 (UX Tools 2024) [P]; 12,1 % für Portfolios [S] |
| Photoshop / Illustrator | Bild- und Vektor-Assets | Keine Designer-Umfragezahl 2025/2026 gefunden [E] |
| Canva | Schnelle Marketing-Grafiken | >265 Mio. MAU, ca. 4 Mrd. USD ARR (Feb. 2026) [S] ([TechCrunch](https://techcrunch.com/2026/02/18/canva-gets-to-4b-in-revenue-as-llm-referral-traffic-rises/)) |
| Penpot | Open-Source-Alternative zu Figma | ca. 55,4k GitHub-Sterne (undatiert) ([GitHub](https://github.com/penpot/penpot)); keine aktuelle Nutzerzahl [U] |
| Sketch | Mac-Legacy-Projekte | 46:1 hinter Figma (UX Tools 2024) [P] |
| Google Stitch | KI-«Vibe Design»-Canvas | Relaunch 19.03.2026 ([The Register](https://www.theregister.com/2026/03/19/google_stitch_vibe_design_update/)); keine Nutzungszahl |
| Research-Tools (Maze, UserTesting, Dovetail, Lookback) | Usability-Tests, Repositories | Keine Pro-Tool-Zahlen; 23,6 % nutzen ein Research-Repository [S] |
| Storybook / Tokens Studio / Zeroheight | Komponenten-Doku, Tokens | Keine Zahlen gefunden [E] |
| Adobe XD | Nicht mehr empfohlen | Wartungsmodus seit 2023, 1,4 % Nutzung [P] |

**Minimal-Setup für Einsteiger:** Figma (Gratis-Plan) mit FigJam, das Stark-Plugin oder ein anderes Kontrast-Plugin, ein KI-Assistent (Claude oder ChatGPT) und Affinity für Bild- und Vektor-Assets. Wer Richtung Design Engineering geht, ergänzt früh VS Code und einen Coding-Agent, denn Figmas Config 2026 hat mit «Code Layers» React-Code direkt auf den Canvas gebracht ([Figma Config 2026](https://www.figma.com/blog/config-2026-recap/)).

## (3) Applikationsentwickler Web: TypeScript, React und Vite sind der Standard-Stack

Im Web ist der Default-Stack klarer als in jeder anderen Entwicklerrolle:

- **Sprache:** JavaScript ist mit 62,0 % die meistgenutzte Sprache insgesamt, TypeScript liegt bei 43,8 % (SO 2026). Innerhalb der JavaScript-Welt schreiben 40 % ausschliesslich TypeScript und nur 6 % reines JavaScript (State of JS 2025, laut [InfoQ](https://www.infoq.com/news/2026/03/state-of-js-survey-2025) [S]). Auf GitHub ist TypeScript seit August 2025 die Nummer 1 nach monatlichen Contributors ([Octoverse 2025](https://blog.github.com/news-insights/octoverse/octoverse-a-new-developer-joins-github-every-second-as-ai-leads-typescript-to-1/)).
- **UI-Library:** React führt mit 41,5 %, Next.js ist mit 20,6 % das dominante Meta-Framework (SO 2026). Die Zufriedenheit mit Next.js sinkt aber, und «Next.js issues» war der häufigste Pain Point bei den Meta-Frameworks ([State of JS 2025 Meta-Frameworks](https://2025.stateofjs.com/en-US/libraries/meta-frameworks/)).
- **Build-Tool:** Vite (28,1 %) hat webpack (14,7 %) klar überholt (SO 2026) und erreicht **98 % Zufriedenheit** ([State of JS 2025 Awards](https://2025.stateofjs.com/en-US/awards/)).
- **Testing:** Vitest und Playwright legten in State of JS 2025 je +14 Punkte zu, das stärkste Wachstum aller Tools.

### Pflicht / Standard

| Tool | Zweck | Beleg |
|---|---|---|
| VS Code | Editor | 70,9 % (SO 2026) [P] |
| Browser-DevTools (Chrome/Firefox) | Debugging, Netzwerk, Performance | Unverzichtbar, aber nicht abgefragt [E] |
| TypeScript (+ HTML/CSS) | Typsichere Web-Entwicklung | TypeScript 43,8 %, HTML/CSS 58,2 % (SO 2026, n = 14'099) [P] ([SO 2026](https://survey.stackoverflow.co/2026/technology)); 40 % nur TypeScript (State of JS 2025) [S] |
| Node.js | JavaScript-Runtime, Tooling | 46,4 % (SO 2026, n = 10'281) [P]; ca. 90 % (State of JS 2025) [S/U] |
| npm oder pnpm | Paketmanager | npm 54,6 %, pnpm 19,0 % und damit vor Yarn 16,7 % (SO 2026) [P] |
| React | UI-Library | 41,5 % (SO 2026) [P] ([SO 2026 Data](https://survey.stackoverflow.co/2026/technology/data)) |
| Vite | Dev-Server und Build | 28,1 % (SO 2026) [P]; 98 % Zufriedenheit (State of JS 2025) [P] ([Awards](https://2025.stateofjs.com/en-US/awards/)) |
| Git + GitHub | Versionierung, CI | siehe Rolle 1 [P] |

### Sehr empfohlen

| Tool | Zweck | Beleg |
|---|---|---|
| Next.js | Full-Stack-React (SSR, Routing) | 20,6 % genutzt, 39,3 % admired (SO 2026) [P]; sinkende Zufriedenheit [P] |
| Tailwind CSS | Utility-First-CSS | Spitzenreiter unter den CSS-Frameworks (State of CSS 2025, n = 5'506); exakte Prozentzahl nicht verifiziert [P/U] ([State of CSS 2025](https://2025.stateofcss.com/en-US/other-tools/)) |
| Vitest | Unit-Tests | +14 Punkte Nutzung, 97 % Zufriedenheit, 83 % Interesse (State of JS 2025) [P] |
| Playwright | End-to-End-Tests | +14 Punkte, 76 % Interesse (State of JS 2025) [P] |
| Linter/Formatter (ESLint + Prettier, oder Biome/oxlint) | Codequalität | Keine primären Nutzungszahlen; oxlint 123 Write-ins (State of JS 2025) [P/E] |
| Docker | Lokale Services, Deployment | 59,1 % (SO 2026) [P] |
| Hosting: Cloudflare oder Vercel | Deployment von Frontends | Cloudflare 24,6 % (am meisten admired: 53,2 %), Vercel 10,7 %, Netlify 5,6 % (SO 2026) [P] |

### Je nach Projekt / Alternativen

| Tool | Zweck | Beleg |
|---|---|---|
| Vue.js / Nuxt | Alternative zu React/Next | Vue 17,2 %, Nuxt 4,4 % (SO 2026) [P] |
| Angular | Enterprise-Frontends | 16,0 %, leicht sinkend (SO 2026 vs. 2025: 18,2 %) [P] |
| Svelte / Astro | Leichte Apps, Content-Sites | Svelte 7,8 % (59,4 % admired), Astro 6,2 % (58,8 % admired) (SO 2026) [P]; Astro mit höchster Zufriedenheit bei den Meta-Frameworks (State of JS 2025) [P] |
| Express / Hono | Server/API in Node | Express 15,6 % (SO 2026) [P]; Hono 95 % Zufriedenheit (State of JS 2025) [P] |
| TanStack Start | Neues Meta-Framework | Häufigster Write-in (235) (State of JS 2025) [P] |
| Bun | Schnelle Runtime / Paketmanager | 8,7 % (SO 2026) [P] |
| webpack, Yarn, jQuery, Jest | Legacy-Projekte | webpack 14,7 %, Yarn 16,7 %, jQuery 19,7 % (SO 2026) [P]; Jest ist laut State of JS 2025 noch das meistgenutzte Test-Tool, verliert aber an Zufriedenheit [P] ([Testing](https://2025.stateofjs.com/en-US/libraries/testing/)) |
| Sass | CSS-Präprozessor | Nr. 1 unter den Präprozessoren, Nutzung sinkend (State of CSS 2025) [P/U] |
| WordPress / Shopify / Wix / Webflow | CMS bzw. Shop-Systeme | WordPress 37,6 % aller Websites, 57,2 % CMS-Marktanteil; Shopify 5,6 %; Wix 4,1 %; Webflow 0,8 % (W3Techs, 15.12.2026) [P] ([W3Techs](https://w3techs.com/technologies/overview/content_management)) |

**Minimal-Setup für Einsteiger:** VS Code mit Node.js (LTS) und npm, ein Vite-Projekt mit React und TypeScript, die Browser-DevTools, Git/GitHub und ein Gratis-Deployment auf Cloudflare Pages oder Vercel. Tailwind, Vitest und Playwright folgen, sobald das erste Projekt steht. Next.js lohnt sich erst, wenn Server-Rendering oder Full-Stack-Routing wirklich gebraucht wird.

## (4) Applikationsentwickler Datenbanken: PostgreSQL gewinnt, SQL bleibt Kernkompetenz

**PostgreSQL ist der klare Standard** für Anwendungsentwickler. 57,9 % der Datenbank-Antwortenden nutzen es (SO 2026, n = 12'061), vor SQLite (42,1 %) und MySQL (35,1 %). SQLite hat MySQL 2026 erstmals überholt ([SO 2026 Data](https://survey.stackoverflow.co/2026/technology/data); bestätigt durch [DevOps Digest](https://devopsdigest.com/developers-positive-about-ai-trust-remains-conditional)). Fünf der sechs meistgenutzten Systeme sind relational. 73,3 % aller Befragten haben im letzten Jahr eine Datenbank genutzt, und SQL ist mit 58,4 % die zweithäufigste Sprache überhaupt ([SO 2026](https://survey.stackoverflow.co/2026/technology)). **SQL und relationale Datenmodellierung** (Normalisierung, Indizes, Transaktionen, Migrationen) sind deshalb die übertragbarste Fähigkeit dieser Rolle.

Wichtig ist der Unterschied zwischen Popularitätsindex und Entwicklerpraxis. Im DB-Engines-Ranking vom November 2026 liegt **Oracle auf Platz 1** (1096 Punkte), gefolgt von MySQL, SQL Server und PostgreSQL. PostgreSQL ist dort als einziges Top-4-System im Plus (+38) und nur 3,84 Punkte hinter SQL Server ([x-cmd, Zusammenfassung](https://www.x-cmd.com/blog/261210-database-ladder/)) [U]. Unter Entwicklern nutzen dagegen nur 9,4 % Oracle. Der DB-Engines-Wert misst Suchinteresse, Stelleninserate und Erwähnungen. Er bildet also eher den Arbeitsmarkt in Grossfirmen ab als die Wahl für neue Projekte.

### Pflicht / Standard

| Tool | Zweck | Beleg |
|---|---|---|
| SQL | Abfragen, Schema, Datenmodellierung | 58,4 % Sprachnutzung (SO 2026) [P]; 73,3 % nutzen eine DB [P] |
| PostgreSQL (inkl. psql) | Standard-Datenbank für neue Projekte | 57,9 % genutzt, 62,3 % admired (SO 2026) [P] |
| SQLite | Eingebettete DB, Tests, Mobile, Prototypen | 42,1 % (SO 2026) [P] |
| DB-GUI: DBeaver (gratis), DataGrip (kommerziell) oder pgAdmin | Schema-Browser, Abfragen, Export | Keine repräsentativen Nutzungszahlen. JetBrains sah 2022 einen Trend zu universellen Tools wie DataGrip und DBeaver [E]. DataGrip-Umfrage 2026: CSAT 84,7 % (n = 1'420) [S] ([JetBrains](https://blog.jetbrains.com/datagrip/2026/11/03/datagrip-and-database-tools-user-experience-survey-3-results/)) |
| Migrations-Tool bzw. ORM der eigenen Sprache | Versionierte Schemaänderungen | Siehe unten. Für Flyway, Liquibase, EF Core, Hibernate und SQLAlchemy keine Zahlen [E] |
| Docker | Datenbanken lokal reproduzierbar starten | 59,1 % (SO 2026) [P] |

### Sehr empfohlen

| Tool | Zweck | Beleg |
|---|---|---|
| MySQL / MariaDB | Weit verbreitete relationale DBs | MySQL 35,1 %, MariaDB 20,3 % (SO 2026) [P] |
| Redis bzw. Valkey | Cache, Queues, Sessions | Redis 28,3 %; Valkey (Redis-Fork) 5,0 % mit 56,2 % admired (SO 2026) [P] |
| Microsoft SQL Server + SSMS | .NET-/Enterprise-Umfeld | SQL Server 27,1 % (SO 2026) [P]; SSMS ohne Zahl [E] |
| TypeScript-ORM: Prisma oder Drizzle (+ Kysely) | Typsicherer DB-Zugriff in Node | npm-Downloads/30 Tage (Juli 2026): prisma 55,3 Mio., drizzle-orm 48,1 Mio., kysely 38,5 Mio. Herstellerquelle Prisma, Downloads ≠ Entwickler [S] ([Prisma](https://www.prisma.io/blog/how-prisma-orm-became-the-most-downloaded-orm-for-node-js)) |
| EF Core (.NET), Hibernate/JPA (Java), SQLAlchemy (Python), Flyway/Liquibase | ORM und Migrationen je Ökosystem | Etablierte Standards, keine Umfragezahlen gefunden [E] |
| PostgreSQL + pgvector | Vektorsuche für KI-Features ohne Zusatz-DB | Keine Nutzungszahl. Vektorfunktionen sind zunehmend in PostgreSQL und Oracle integriert [U/E] |

### Je nach Projekt / Alternativen

| Tool | Zweck | Beleg (SO 2026, n = 12'061, sofern nicht anders angegeben) [P] |
|---|---|---|
| MongoDB | Dokumenten-DB | 19,0 % (2025: 24,0 %) |
| Elasticsearch | Volltextsuche, Logs | 14,8 % |
| Oracle | Enterprise-Legacy | 9,4 %; DB-Engines Rang 1 [U] |
| DynamoDB / Cosmos DB | Serverless-NoSQL in AWS/Azure | 9,3 % / 4,3 % |
| Supabase | Managed Postgres + Auth (BaaS) | 7,7 % als DB, 6,9 % als Cloud-Plattform; stärkster BaaS-Anstieg (2025: 6,0 %) |
| Firebase / Cloud Firestore | BaaS, v. a. Mobile | Firebase 11,1 % als Cloud-Plattform; Firestore 4,8 %; Realtime DB 4,2 % |
| BigQuery / Snowflake / Databricks | Data Warehouse, Analytics | BigQuery 6,7 %, Snowflake 4,5 %; DB-Engines: Databricks +45, Snowflake +20 Punkte [U] |
| DuckDB / ClickHouse | Analytische Abfragen | 5,7 % (50,6 % admired) / 3,6 % (50,6 % admired) |
| Neo4j | Graph-DB | 2,8 % |
| Qdrant / Milvus / Pinecone | Dedizierte Vektor-DBs | Nicht in der SO-Liste; DB-Engines: Qdrant +3,3, Milvus +2,7 Punkte [U] |

**Minimal-Setup für Einsteiger:** PostgreSQL in einem Docker-Container, `psql` sowie DBeaver oder pgAdmin als GUI, SQLite für kleine Projekte und Tests, ein Migrations-Tool bzw. ORM der eigenen Sprache (z. B. Prisma oder Drizzle in TypeScript, EF Core in .NET) und Git für die Migrationsdateien. Die Zeit fliesst am besten zuerst in SQL und Datenmodellierung und erst danach in NoSQL- oder Vektor-Spezialsysteme.

## (5) Applikationsentwickler Mobile Apps: Die Stores schreiben die Toolchain vor

In keiner anderen Rolle sind Tools so direkt durch Plattformregeln erzwungen. Seit **28. April 2026** akzeptiert Apple nur noch Uploads, die mit **Xcode 26 und einem iOS-26-SDK** gebaut wurden ([Apple Developer](https://developer.apple.com/news/upcoming-requirements/?id=04282026a)). Seit **31. August 2026** müssen neue Apps und Updates bei Google Play **Android 16 (API 36)** als Target haben. Eine Verlängerung bis 1. November 2026 war möglich ([Play Console Help](https://support.google.com/googleplay/android-developer/answer/11926878?hl=en)). Für iOS braucht es damit faktisch einen Mac, denn Xcode läuft nur auf macOS [E]. Bei den Cloud-Builds von Expo EAS oder Xcode Cloud steht der Mac auf der Serverseite. Unabhängig vom Framework braucht jedes Mobile-Team **App Store Connect mit TestFlight** und die **Google Play Console**.

Bei Cross-Platform ist die Datenlage dünn. Die letzten verifizierten Primärwerte stammen aus **Stack Overflow 2024**: Flutter 9,4 %, React Native 8,4 %, .NET MAUI 3,1 %, Ionic 2,5 %, Capacitor 1,8 % ([SO 2024](https://survey.stackoverflow.co/2024/technology)). In SO 2025 fehlte die Frage. Die SO-2026-Werte für Mobile-Frameworks wurden in den Notizen nicht geprüft. Blogzahlen wie «Flutter 13,55 % / React Native 14,51 % (SO 2025)» liessen sich auf den offiziellen Seiten nicht finden und gelten als **unbestätigt oder falsch** [U]. Kotlin Multiplatform wächst: Es ist seit November 2023 stabil, und laut dem Herstellerbericht von JetBrains hat sich Kotlins Präsenz in den Top-10'000-App-Store-Apps zwischen 2024 und Mitte 2026 fast verdreifacht ([State of Kotlin 2026](https://kotlinlang.org/assets/state-of-kotlin-2026.pdf)) [S, Hersteller]. Eine unabhängige Prozentzahl fehlt.

### Pflicht / Standard

Man wählt einen der beiden Wege: nativ oder Cross-Platform.

| Tool | Zweck | Beleg |
|---|---|---|
| **Nativ Android:** Android Studio + Kotlin + Jetpack Compose | IDE, Sprache, UI-Toolkit | Android Studio 14,2 % (SO 2026, n = 13'193) [P]; Kotlin 10,8 % (SO 2026) [P]; Kotlin 2.3.0 seit Dez. 2025 ([JetBrains](https://blog.jetbrains.com/kotlin/2025/12/kotlin-2-3-0-released/)); Compose ohne Nutzungszahl [E] |
| **Nativ iOS:** Xcode 26 + Swift + SwiftUI (Mac nötig) | IDE, Sprache, UI-Toolkit | Xcode 26 seit 28.04.2026 Pflicht [P]; Xcode 10,0 % (SO 2026) [P]; Swift 5,4 % (SO 2025) [P]; SwiftUI 4,3 % (SO 2024) [P] |
| **Cross-Platform:** Flutter (Dart) *oder* React Native mit Expo | Eine Codebasis für iOS und Android | Flutter 9,4 %, React Native 8,4 % (SO 2024) [P]; Dart 5,9 % (SO 2025) [P]; Expo SDK 55 bringt RN 0.83, SDK 56 RN 0.85 ([Expo SDK 55](https://expo.dev/changelog/sdk-55); [SDK 56](https://expo.dev/changelog/sdk-56)) [P] |
| App Store Connect + TestFlight | iOS-Beta und -Veröffentlichung | Für den App Store zwingend [P] |
| Google Play Console | Android-Tracks und -Veröffentlichung | Zwingend; targetSdk 36 seit 31.08.2026 [P] |
| Emulator/Simulator + echtes Testgerät | Testen | Bestandteil von Android Studio/Xcode [E] |

### Sehr empfohlen

| Tool | Zweck | Beleg |
|---|---|---|
| Firebase (Auth, Firestore, FCM, Crashlytics, Analytics) | Backend-as-a-Service | Firebase 11,1 % als Cloud-Plattform (SO 2026) [P]; 13,1 % (SO 2025) [P] |
| Crash-Reporting: Firebase Crashlytics oder Sentry | Abstürze und Fehler im Feld | Keine Mobile-Zahlen. Sentry 20 % beim API-Monitoring (Postman 2025, andere Population) [E] |
| Build/Release: fastlane bzw. EAS (Expo) | Signieren, Builds, Store-Upload automatisieren | Keine Nutzungszahlen gefunden [E] |
| Plattform-Tests: XCTest/XCUITest, Espresso/Compose UI Test | Unit- und UI-Tests | Keine Nutzungszahlen gefunden [E] |
| Git + GitHub Actions | Versionierung und CI | siehe Rollen 1 und 6 [P] |

### Je nach Projekt / Alternativen

| Tool | Zweck | Beleg |
|---|---|---|
| Kotlin Multiplatform / Compose Multiplatform | Geteilte Logik und UI ab Kotlin | Stabil seit Nov. 2023; Nutzer u. a. Duolingo, Netflix, Cash App ([kotlinlang.org](https://kotlinlang.org/docs/multiplatform/cross-platform-frameworks.html)) [P]; keine unabhängige Prozentzahl |
| .NET MAUI | Cross-Platform für C#-Teams | 3,1 % (SO 2024) [P]; Nachfolger des eingestellten Xamarin [E] |
| Ionic / Capacitor | Web-Tech als App | 2,5 % / 1,8 % (SO 2024) [P] |
| Supabase | Open-Source-Alternative zu Firebase | 7,7 % als DB (SO 2026) [P] |
| Xcode Cloud / Bitrise / Codemagic | Mobile-CI/CD | Keine Zahlen [E] |
| Maestro / Appium / Detox | Cross-Platform-End-to-End-Tests | Keine Zahlen [E] |
| Unity | Mobile Games | Siehe Rolle 6c |

**Minimal-Setup für Einsteiger:** Für Android allein reichen Android Studio mit Kotlin und Jetpack Compose, der eingebaute Emulator und ein Google-Play-Developer-Konto. Wer beide Plattformen ohne eigenen Mac anpeilt, nimmt React Native mit Expo (Cloud-Builds über EAS) oder Flutter mit VS Code bzw. Android Studio. Dazu kommen Firebase für Login und Daten sowie Git. Für iOS-Releases braucht es zusätzlich ein Apple-Developer-Konto mit TestFlight. Die Kosten der Konten wurden nicht geprüft.

## (6) Andere Bereiche: Backend, Desktop, Games und DevOps sind fragmentiert

### (6a) Backend/API: Kein Framework über 20 %, aber Postman und REST als Konstanten

Im Backend gibt es keinen Monopolisten. ASP.NET Core (19,9 %) und FastAPI (18,5 %) führen knapp vor Express (15,6 %) und Spring Boot (12,8 %) (SO 2026, n = 10'281) ([SO 2026 Data](https://survey.stackoverflow.co/2026/technology/data)). FastAPI stieg seit 2025 von 14,8 % auf 18,5 %, Express fiel von 19,9 % auf 15,6 %. Das passt zum Boom von KI-Backends in Python, ist wegen der kleineren 2026er-Basis aber nicht gesichert. Konstant sind die Werkzeuge rund um das Framework: **REST nutzen 93 %** der API-Teams, **Postman** ist mit 32,6 % das Standard-Testtool, und Bruno kommt auf nur 0,6 % ([Postman State of the API 2025](https://www.postman.com/state-of-api/2025/); SO 2026).

| Stufe | Tool | Zweck | Beleg |
|---|---|---|---|
| Pflicht | Ein Framework: ASP.NET Core (C#), FastAPI/Django/Flask (Python), Express/NestJS (Node), Spring Boot (Java) | Server-Logik, APIs | 19,9 / 18,5 / 15,6 / 12,8 %; Django 11,3 %, Flask 12,5 %, NestJS 5,8 % (SO 2026) [P] |
| Pflicht | Postman (inkl. Newman) | API-Tests, Collections | 32,6 % (SO 2026, n = 10'604) [P] |
| Pflicht | REST + OpenAPI | API-Design und -Dokumentation | REST 93 % (Postman 2025, >5'700 Befragte) [P]; OpenAPI ohne Zahl [E] |
| Pflicht | PostgreSQL, Docker, Git + CI | Daten, Laufzeitumgebung, Pipeline | siehe Rollen 1 und 4; GitHub Actions 54 % der API-Teams (Postman 2025) [P] |
| Sehr empfohlen | IDE der Sprache: IntelliJ IDEA, Visual Studio, Rider, PyCharm | Refactoring, Debugging | 24,3 / 27,6 / 7,0 / 13,5 % (SO 2026) [P] |
| Sehr empfohlen | Monitoring: Grafana, Sentry, Elastic | Betrieb, Fehleranalyse | 36 / 20 / 20 %; 17 % haben gar kein Monitoring (Postman 2025) [P] |
| Je nach Projekt | GraphQL, WebSockets, Webhooks | Spezielle API-Stile | 33 / 35 / 50 % (Postman 2025) [P] |
| Je nach Projekt | API-Gateway (AWS API Gateway, Azure) | Routing, Auth, Rate-Limits | AWS 47 %, Azure 26 % (Postman 2025) [P] |
| Je nach Projekt | Laravel (PHP), Go, Rust | Alternative Stacks | Laravel 7,6 %; Go 16,5 %, Rust 18,0 % als Sprachen (SO 2026) [P] |
| Je nach Projekt | Bruno / Insomnia | Postman-Alternativen | Bruno 0,6 % (SO 2026) [P]; Insomnia ohne Zahl |

**Minimal-Setup:** eine Sprache mit einem Framework, zum Beispiel Python mit FastAPI oder C# mit ASP.NET Core. Dazu PostgreSQL in Docker, Postman, VS Code oder die passende JetBrains-IDE, Git sowie GitHub Actions für Tests.

### (6b) Desktop: Visual Studio ist messbar, die Frameworks sind es nicht

Für Desktop-Frameworks gibt es 2025/2026 **keine belastbaren Nutzungszahlen**. Electron, Tauri, Qt, WPF, WinUI, .NET MAUI, Avalonia und JavaFX tauchten in den abgerufenen Umfragedaten nicht auf. Messbar ist nur die IDE-Seite: Visual Studio hat 27,6 % und Rider 7,0 % (SO 2026). Visual Studio liegt damit knapp hinter Notepad++ auf Platz 3 ([Visual Studio Magazine](https://visualstudiomagazine.com/articles/2026/10/06/stack-overflow-2026-survey-vs-code-leads-visual-studio-takes-third.aspx), nur Schlagzeile [S]). Zu Tauri gibt es einen qualitativen Befund: Es lag in State of JS 2024 an der Spitze der Retention ([State of JS 2024](https://2024.stateofjs.com/en-US/libraries/mobile_desktop/)). Die folgende Einteilung ist deshalb überwiegend Einschätzung [E].

| Stufe | Tool | Zweck | Beleg |
|---|---|---|---|
| Pflicht (Windows/.NET-Linie) | Visual Studio + .NET (WPF, WinForms, WinUI) | Native Windows-Apps | Visual Studio 27,6 % (SO 2026) [P]; .NET 8+ 19,2 % (SO 2025) [P] |
| Pflicht (Web-Tech-Linie) | Electron oder Tauri | Desktop-Apps mit HTML/JS (Tauri mit Rust-Kern, kleinere Binaries) | Tauri mit Top-Retention (State of JS 2024) [P]; keine Nutzungszahlen [E] |
| Je nach Projekt | Avalonia / .NET MAUI | Cross-Platform-.NET | Keine Zahlen [E] |
| Je nach Projekt | Qt (C++), JavaFX | Industrie/Embedded bzw. Java-Desktop | Keine Zahlen [E] |
| Sehr empfohlen | Rider | Cross-Platform-.NET-IDE | 7,0 % (SO 2026) [P] |

**Minimal-Setup:** Visual Studio Community mit .NET für Windows-Apps, oder VS Code mit Node.js plus Electron bzw. Tauri für Cross-Platform. Git gehört in beiden Fällen dazu.

### (6c) Games: Unreal führt knapp, Eigen-Engines holen bei AAA auf

Die Engine-Landschaft verschiebt sich messbar. Im GDC-Report vom **Januar 2026** (über 2'300 Befragte) lag Unreal bei 42 % und Unity bei 30 % als Haupt-Engine. Godot kam bei neueren Indie-Studios auf 11 % ([GDC 2026](https://gdconf.com/article/gdc-2026-state-of-the-game-industry-reveals-impact-of-layoffs-generative-ai-and-more/)) [P]. Der GDC-Report vom **November 2026** (über 2'600 Befragte) zeigt Unreal 35 %, Unity 28 % und Eigen-Engines 23 %. Bei AAA überholten die Eigen-Engines Unreal mit 53 % gegenüber 41 %, und Godot erreicht 14 % bei neu gegründeten Indie-Studios. Diese Werte sind nur über [AUTOMATON](https://automaton-media.com/articles/newsjp/20261113-479125/) belegt [S]. GDC selbst weist auf eine lockere Definition von «in-house» und mögliche Stichprobenunterschiede hin. Die JetBrains-Herstellerumfrage misst «irgendeine genutzte Engine» und kommt deshalb auf andere Werte, etwa Unity 57–64 % ([JetBrains State of GameDev 2025](https://lp.jetbrains.com/the-state-of-gamedev-2025/)) [P, Hersteller].

| Stufe | Tool | Zweck | Beleg |
|---|---|---|---|
| Pflicht (eine Engine) | Unreal Engine (C++/Blueprints) | AAA/AA, High-End-3D | 35 % (GDC Nov. 2026) [S]; 42 % (GDC Jan. 2026) [P] |
| Pflicht (eine Engine) | Unity (C#) | Indie, Mobile, 2D/3D | 28 % (GDC Nov. 2026) [S]; 30 % (Jan. 2026) [P]; 54 % älterer Indie-Studios (Jan. 2026) [P] |
| Pflicht (eine Engine) | Godot (GDScript/C#) | Open-Source-Indie | 14 % neuer Indie-Studios (Nov. 2026) [S]; 31 % bei Hobbyisten (JetBrains 2025) [P, Hersteller] |
| Pflicht | IDE: Visual Studio oder Rider (bzw. VS Code) | Code der Engine | AAA: Visual Studio 60 %, VS Code 58 %, Rider 39 %; mittelgrosse Indie: Rider 50 % (JetBrains 2025) [P, Hersteller, Rider-lastige Stichprobe] |
| Pflicht | Blender | 3D-Modelle, Animation | 43–47 % über alle Studiogrössen (JetBrains 2025) [P, Hersteller] |
| Sehr empfohlen | Git (mit LFS) bzw. Perforce | Versionierung grosser Assets | Keine Zahlen [E] |
| Sehr empfohlen | KI-Tools (ChatGPT, Gemini, Copilot) | Code, Texte, Konzepte | 36 % nutzen GenAI; unter LLM-Nutzern ChatGPT 74 %, Gemini 37 %, Copilot 22 % (GDC Jan. 2026) [P] |
| Je nach Projekt | Maya | AAA-Animation | 43 % AAA, 5 % Hobby (JetBrains 2025) [P, Hersteller] |
| Je nach Projekt | Eigen-Engine (C++) | AAA-Studios | 53 % bei AAA (GDC Nov. 2026) [S] |

**Minimal-Setup:** Godot oder Unity (beide gratis im Einstieg) bzw. Unreal für 3D-Ambitionen, dazu Visual Studio Community oder Rider, Blender und Git mit LFS. Die Lizenzbedingungen der Engines wurden in dieser Studie nicht geprüft.

### (6d) DevOps/Cloud: Docker, Kubernetes und AWS bilden die Basis

DevOps hat die stabilste Rangordnung:

- **Cloud:** AWS führt mit 41,8 % vor Azure (25,1 %), Cloudflare (24,6 %) und Google Cloud (24,5 %) (SO 2026, n = 10'889). JetBrains 2025 bestätigt den Abstand mit AWS 43 % gegenüber je 22 % für GCP und Azure ([JetBrains DevEco 2025](https://blog.jetbrains.com/research/2025/10/state-of-developer-ecosystem-2025/)) [S].
- **Kubernetes:** 82 % der Container-Nutzer betreiben es in Produktion, und 66 % der Organisationen nutzen es für GenAI-Workloads ([CNCF 2025](https://www.cncf.io/announcements/2026/01/20/kubernetes-established-as-the-de-facto-operating-system-for-ai-as-production-use-hits-82-in-2025/), n = 628).
- **Infrastructure as Code:** Terraform (18,3 %) liegt etwa fünfmal vor dem Fork OpenTofu (3,6 %) (SO 2026).
- **CI/CD:** GitHub Actions führt mit 62 % bei privaten und 41 % bei Firmenprojekten ([JetBrains State of CI/CD 2025](https://blog.jetbrains.com/teamcity/2025/10/the-state-of-cicd/), n = 805) [S, da die Blogseite 403 lieferte].

| Stufe | Tool | Zweck | Beleg |
|---|---|---|---|
| Pflicht | Linux + Bash | Server, Skripte | Bash/Shell 51,3 % (SO 2026) [P] |
| Pflicht | Docker / Docker Compose | Container | 59,1 % (SO 2026) [P] |
| Pflicht | Ein Hyperscaler: AWS (alternativ Azure/GCP) | Cloud-Infrastruktur | AWS 41,8 %, Azure 25,1 %, GCP 24,5 % (SO 2026) [P] |
| Pflicht | Kubernetes | Orchestrierung | 26,0 % (SO 2026) [P]; 82 % in Produktion bei Container-Nutzern (CNCF 2025) [P] |
| Pflicht | Terraform | Infrastructure as Code | 18,3 % (SO 2026) [P] |
| Pflicht | GitHub Actions | CI/CD | 62 % privat / 41 % Organisationen (JetBrains CI/CD 2025) [S]; 54 % bei API-Teams (Postman 2025) [P] |
| Sehr empfohlen | Grafana (+ Prometheus) | Monitoring, Dashboards | Grafana 36 % (Postman 2025) [P]; Prometheus ohne Zahl [E] |
| Sehr empfohlen | Ansible | Konfigurationsmanagement | 12,0 % (SO 2026) [P] |
| Sehr empfohlen | Cloudflare | CDN, Edge, DNS, Security | 24,6 %, am meisten admired (53,2 %) (SO 2026) [P] |
| Je nach Projekt | GitLab CI / Jenkins / Azure DevOps | Alternative CI | GitLab 24/34 %, Jenkins 14/31 % (privat/Org.) [S]; AWS DevOps 34 %, Azure DevOps 29 % (Postman 2025) [P] |
| Je nach Projekt | OpenTofu | Open-Source-Terraform-Fork | 3,6 % (SO 2026) [P] |
| Je nach Projekt | Helm, Argo CD, OpenTelemetry, Datadog, Elastic | GitOps, Observability | Elastic 20 % (Postman 2025) [P]; Rest ohne Zahl [E] |

**Minimal-Setup:** Linux (oder WSL) mit Bash, Docker, ein AWS-Konto mit Free Tier (Konditionen nicht geprüft), Terraform, GitHub Actions und lokal ein kleiner Kubernetes-Cluster wie kind oder k3d [E]. Grafana kommt dazu, sobald etwas dauerhaft läuft.

## Bekannte Lücken und Unsicherheiten

Folgende Punkte konnten nicht oder nur indirekt belegt werden. Sie sind die wichtigsten Gründe, die Einteilung nicht als endgültig zu lesen:

- **Rollenübergreifend:**
  - keine aktuelle Prozentzahl für Git selbst
  - keine Zahlen zu Slack/Teams als Arbeitsplatz-Chat
  - keine Zahlen zu Terminal-Emulatoren und Betriebssystemen
  - keine Profi-Aufschlüsselung für SO 2026
  - die JetBrains-2026-Primärdaten waren nicht abrufbar (403)
- **Design:**
  - keine 2026er-Anteile für Sketch, Penpot, Framer, Photoshop, Illustrator und Affinity
  - keine Pro-Tool-Zahlen für Research- und Design-System-Tools (Maze, UserTesting, Dovetail, Storybook, Tokens Studio)
  - der Status von Adobe XD im Creative-Cloud-Katalog vom Dezember 2026 ist unbestätigt
- **Web:**
  - keine exakten State-of-JS-Prozentwerte für Vue, Angular, Svelte, Jest, Cypress, ESLint, Prettier und Biome (nur interaktive Charts)
  - die Sekundärquellen zu Vite und webpack widersprechen sich
  - keine Prozentwerte für Tailwind, Sass und shadcn/ui
- **Datenbanken:**
  - DB-Engines Dezember 2026 war nicht abrufbar; November 2026 ist nur sekundär belegt
  - keine Nutzungszahlen für DB-GUIs, Flyway, Liquibase, EF Core, Hibernate, SQLAlchemy, Neon, PlanetScale, RDS, pgvector und Pinecone
- **Mobile:**
  - keine Primärwerte 2025/2026 für Flutter, React Native, KMP und MAUI; die SO-2026-Werte zu Mobile-Frameworks wurden nicht geprüft
  - genaue Dezember-Versionen von Xcode 26.x, Android Studio («Quail 4» unbestätigt), Swift und Flutter (3.50 unbestätigt) sind offen
  - keine Zahlen zu fastlane, EAS, Testing-Tools, Crashlytics und Sentry im Mobile-Kontext
- **Andere:**
  - keine Zahlen zu Desktop-Frameworks
  - der GDC-Report vom November 2026 ist nur sekundär belegt
  - keine Zahlen zu Prometheus, Datadog, OpenTelemetry, Helm und Argo CD
  - keine Zahl zur Nutzung von OpenAPI
- **Preise und Lizenzen:** wurden für keine Rolle systematisch geprüft.

## Fazit

Die eigentliche Erkenntnis dieser Studie ist, dass sich die Frage «Welche Tools braucht man?» 2026 in zwei Schichten teilt. Die erste ist ein **rollenübergreifender Sockel**, der sich kaum noch bewegt: Git und GitHub, VS Code, Terminal und Docker. Seit 2025/2026 gehört der KI-Agent als neues Pflichtelement dazu. Interessant ist, dass das Vertrauen in KI deutlich hinter ihrer Nutzung zurückliegt. Damit wird die Fähigkeit, KI-Output zu prüfen (Tests, Code-Review, Quellenkontrolle), selbst zum Werkzeug. Die zweite Schicht ist **rollenspezifisch**, und dort entscheiden unterschiedliche Kräfte. Im Design ist es ein Quasi-Monopol (Figma). Im Web ist es ein Ökosystem-Konsens (TypeScript, React, Vite). Bei Datenbanken ist es ein technischer Gewinner (PostgreSQL). Bei Mobile sind es die Plattformregeln von Apple und Google. In Backend, Desktop, Games und DevOps bleibt der Markt fragmentiert, und dort zählt die Kompetenz in einem Stack mehr als die Wahl des «richtigen» Tools.

Für die Planung folgt daraus: Investitionen in den Sockel und in übertragbare Grundlagen (SQL, HTTP/REST, Container, Versionskontrolle) überdauern Tool-Wechsel. Rollenspezifische Tools lohnen sich dort zuerst, wo der Standard eindeutig ist. Bei fragmentierten Feldern wählt man den Stack nach Zielarbeitgeber oder Projekt, zum Beispiel .NET im Enterprise-Umfeld, Python bei KI-Backends oder Unity und Godot für Indie-Games. Die Daten zeigen ausserdem zwei Bewegungen, die man 2027 beobachten sollte: Designer wandern Richtung Code (41 % arbeiten bereits in der Entwicklung mit), und PostgreSQL steht davor, SQL Server im DB-Engines-Ranking zu überholen. Die zweite Aussage ist eine Projektion aus unbestätigten Sekundärdaten.

## Quellen

**Rollenübergreifend**
- Stack Overflow Developer Survey 2026, Technology: https://survey.stackoverflow.co/2026/technology
- Stack Overflow Developer Survey 2026, Technology Data: https://survey.stackoverflow.co/2026/technology/data
- Stack Overflow Developer Survey 2026, AI: https://survey.stackoverflow.co/2026/ai
- Stack Overflow Blog, Ergebnisse 2026 (06.10.2026): https://stackoverflow.blog/2026/10/06/the-results-of-the-2026-developer-survey-are-here/
- Stack Overflow Developer Survey 2025, Technology: https://survey.stackoverflow.co/2025/technology
- Stack Overflow Developer Survey 2025, AI: https://survey.stackoverflow.co/2025/ai
- Stack Overflow Developer Survey 2024, Technology: https://survey.stackoverflow.co/2024/technology
- GitHub Octoverse 2025: https://blog.github.com/news-insights/octoverse/octoverse-a-new-developer-joins-github-every-second-as-ai-leads-typescript-to-1/
- GIGAZINE zu JetBrains Developer Ecosystem 2026 (sekundär): https://www.gigazine.net/gsc_news/en/20260824-ai-coding-agent-adoption-trends/
- Pragmatic Engineer, AI Tooling 2026: https://newsletter.pragmaticengineer.com/p/ai-tooling-2026
- Visual Studio Magazine (nur Schlagzeile): https://visualstudiomagazine.com/articles/2026/10/06/stack-overflow-2026-survey-vs-code-leads-visual-studio-takes-third.aspx

**Design**
- UX Tools, Interface Design Trends: https://uxtools.co/survey/interface-design/trends
- UX Tools, Interface Design Overview: https://www.uxtools.co/survey/interface-design/overview
- UX Tools, State of Prototyping Spring 2026: https://survey.uxtools.co/spring-2026
- LogRocket, Zusammenfassung des UX Tools Survey (sekundär): https://blog.logrocket.com/ux-design/surprises-trends-from-this-years-design-tools-survey-results/
- Adobe Community, XD im Wartungsmodus: https://community.adobe.com/t5/adobe-xd-discussions/xd-is-in-maintenance-mode-does-that-mean-adobe-is-discontinuing-the-app/m-p/14668486
- Canva Newsroom, neues Affinity: https://canva.com/newsroom/news/all-new-affinity
- TechCrunch, Canva 4 Mrd. USD: https://techcrunch.com/2026/02/18/canva-gets-to-4b-in-revenue-as-llm-referral-traffic-rises/
- Figma Config 2026 Recap: https://www.figma.com/blog/config-2026-recap/
- Figma AI Report 2026: https://www.figma.com/blog/2026-ai-report/
- Stark für Figma: https://www.getstark.co/figma
- The Register, Google Stitch: https://www.theregister.com/2026/03/19/google_stitch_vibe_design_update/
- Penpot auf GitHub: https://github.com/penpot/penpot

**Web**
- State of JavaScript 2025, Awards: https://2025.stateofjs.com/en-US/awards/
- State of JavaScript 2025, Meta-Frameworks: https://2025.stateofjs.com/en-US/libraries/meta-frameworks/
- State of JavaScript 2025, Testing: https://2025.stateofjs.com/en-US/libraries/testing/
- InfoQ zu State of JS 2025 (sekundär): https://www.infoq.com/news/2026/03/state-of-js-survey-2025
- State of CSS 2025, Other Tools: https://2025.stateofcss.com/en-US/other-tools/
- W3Techs CMS-Übersicht (15.12.2026): https://w3techs.com/technologies/overview/content_management

**Datenbanken**
- DevOps Digest zu SO 2026: https://devopsdigest.com/developers-positive-about-ai-trust-remains-conditional
- x-cmd, DB-Engines November 2026 (sekundär, unbestätigt): https://www.x-cmd.com/blog/261210-database-ladder/
- Prisma Blog, npm-Downloads (Hersteller): https://www.prisma.io/blog/how-prisma-orm-became-the-most-downloaded-orm-for-node-js
- JetBrains DataGrip UX Survey #3: https://blog.jetbrains.com/datagrip/2026/11/03/datagrip-and-database-tools-user-experience-survey-3-results/

**Mobile**
- Apple Developer, Upcoming Requirements: https://developer.apple.com/news/upcoming-requirements/?id=04282026a
- Google Play Console Help, Target API Level: https://support.google.com/googleplay/android-developer/answer/11926878?hl=en
- JetBrains Kotlin 2.3.0: https://blog.jetbrains.com/kotlin/2025/12/kotlin-2-3-0-released/
- State of Kotlin 2026 (Hersteller): https://kotlinlang.org/assets/state-of-kotlin-2026.pdf
- kotlinlang.org, Cross-Platform Frameworks: https://kotlinlang.org/docs/multiplatform/cross-platform-frameworks.html
- Expo Changelog SDK 55: https://expo.dev/changelog/sdk-55
- Expo Changelog SDK 56: https://expo.dev/changelog/sdk-56

**Backend, Desktop, Games, DevOps**
- Postman State of the API 2025: https://www.postman.com/state-of-api/2025/
- State of JS 2024, Mobile & Desktop: https://2024.stateofjs.com/en-US/libraries/mobile_desktop/
- GDC State of the Game Industry 2026 (Januar): https://gdconf.com/article/gdc-2026-state-of-the-game-industry-reveals-impact-of-layoffs-generative-ai-and-more/
- AUTOMATON zu GDC November 2026 (sekundär): https://automaton-media.com/articles/newsjp/20261113-479125/
- JetBrains State of GameDev 2025 (Hersteller): https://lp.jetbrains.com/the-state-of-gamedev-2025/
- JetBrains State of Developer Ecosystem 2025: https://blog.jetbrains.com/research/2025/10/state-of-developer-ecosystem-2025/
- JetBrains State of CI/CD 2025: https://blog.jetbrains.com/teamcity/2025/10/the-state-of-cicd/
- CNCF Annual Cloud Native Survey 2025: https://www.cncf.io/announcements/2026/01/20/kubernetes-established-as-the-de-facto-operating-system-for-ai-as-production-use-hits-82-in-2025/
