# Allgemeine Entwickler-Tools (rollenübergreifend), Stand Dezember 2026

Method note: the main primary source is the **Stack Overflow Developer Survey 2026**, published 6 Oct 2026, with 30,903 valid responses from 169 countries. Each question has its own base, often only about 10k to 14k respondents, so every figure below gives its n. Where the 2026 pages I could reach did not show a category, I used the **2025** survey and labelled it. JetBrains blog pages returned HTTP 403, so the JetBrains 2026 figures come through a secondary report (GIGAZINE) and are marked that way.

## Which IDEs/editors are most used?

### Takeaway
VS Code is clearly the leading editor at about 71% (SO 2026). Behind it, four tools sit close together at about 24 to 28%: Notepad++, Visual Studio, Vim and IntelliJ IDEA. Among AI-native editors, Cursor is at about 15%. Neovim (14.7%) and Zed (11.4%) are notable 2026 risers or newcomers.

### Cited Findings
- **SO 2026, IDEs (n = 13,193):** VS Code 70.9% (9,350); Notepad++ 27.8%; Visual Studio 27.6%; Vim 27.2%; IntelliJ IDEA 24.3%; Cursor 14.9%; Neovim 14.7%; Android Studio 14.2%; PyCharm 13.5%; Nano 12.1%; Zed 11.4%; Jupyter 11.4%; Xcode 10.0%; Sublime Text 9.8%; VSCodium 7.7%; Rider 7.0%; Eclipse 6.9%; WebStorm 6.7%; GitHub Codespaces 6.6%; PhpStorm 5.6% — [SO Survey 2026 Technology Data](https://survey.stackoverflow.co/2026/technology/data)
- Secondary confirmation: in 2026, Visual Studio is third, narrowly behind Notepad++ — [Visual Studio Magazine, 06.10.2026](https://visualstudiomagazine.com/articles/2026/10/06/stack-overflow-2026-survey-vs-code-leads-visual-studio-takes-third.aspx) (page returned 403; only the headline was seen in search results)
- **SO 2025, comparison (n = 26,143):** VS Code 75.9%; Visual Studio 29%; Notepad++ 27.4%; IntelliJ IDEA 27.1%; Vim 24.3%; Cursor 17.9%; PyCharm 15%; Android Studio 15%; Jupyter 14.1%; Neovim 14%; Nano 12.2%; Sublime 10.5%; Xcode 10%; Claude Code 9.7%; Windsurf 4.9% — [SO Survey 2025 Technology](https://survey.stackoverflow.co/2025/technology)
- SO 2026 overall: 76.5% of respondents use an "IDE or agent-assisted developer tools" (n = 16,241) — [SO Survey 2026 Technology](https://survey.stackoverflow.co/2026/technology)

### Inferences
- Between 2025 and 2026, VS Code (-5 pp) and Cursor (-3 pp) both dropped slightly. One likely reason is that terminal agents such as Claude Code have moved work out of the editor. Claude Code no longer appears in the 2026 IDE list, which suggests it was moved into the AI agent question. The cause is an inference, not stated in the source.
- In 2026 the terminal editors are strong: Vim 27.2% and Neovim 14.7%. That fits terminal-based agent workflows.

### Gaps
- The JetBrains Developer Ecosystem 2025/2026 IDE shares could not be retrieved (blog.jetbrains.com returned 403).

## Version control and hosting (Git, GitHub, GitLab)

### Takeaway
GitHub is the dominant hosting platform: 81.1% of respondents in SO 2025, and more than 180 million developers on GitHub according to Octoverse 2025. GitLab is at about 36% (SO 2025). I could not verify an explicit Git usage figure for 2025 or 2026.

### Cited Findings
- **SO 2025, "Code documentation and collaboration tools" (n = 30,065):** GitHub 81.1%; Jira 46.4%; GitLab 35.6%; Markdown files 34.8%; Confluence 32.8%; Azure DevOps 16.6%; Notion 16.5%; Obsidian 16.1%; Google Workspace 15.2%; Miro 14.3%; Trello 13.7% — [SO Survey 2025 Technology](https://survey.stackoverflow.co/2025/technology)
- **Octoverse 2025 (published 28.10.2025):** more than 180 million developers on GitHub; about 36 million new in 2025 ("one new developer per second"); about 630 million repositories, about 121 million of them new in 2025; nearly 80% of new developers use Copilot in their first week — [GitHub Octoverse 2025](https://blog.github.com/news-insights/octoverse/octoverse-a-new-developer-joins-github-every-second-as-ai-leads-typescript-to-1/)

### Inferences
- Git remains the de facto standard. Every platform above is Git-based. No current survey figure was found.

### Gaps
- No GitHub or GitLab usage shares from SO 2026 appeared in the retrieved page sections. The data page was truncated. In the 2026 knowledge management question GitLab shows only 0.7%, which is a different question and not comparable.
- No explicit "Git" usage percentage (2025/2026) was verified.

## Containers/infra, package managers, terminals

### Takeaway
Docker is the most widely used general-purpose infrastructure tool: 59.1% in SO 2026 and 71.1% in SO 2025. Next come npm (about 55%) and pip (about 42%). Kubernetes reaches about 26 to 29%. AWS is the leading cloud at about 42 to 43%.

### Cited Findings
- **SO 2026, cloud/build tools (n = 10,889):** Docker/Docker Compose 59.1%; npm 54.6%; pip 42.1%; AWS 41.8%; Kubernetes 26.0%; Azure 25.1%; Google Cloud 24.5% — [SO Survey 2026 Technology Data](https://survey.stackoverflow.co/2026/technology/data)
- **SO 2025 (n = 24,473):** Docker 71.1%; npm 56.8%; AWS 43.3%; pip 40.9%; Kubernetes 28.5%; Azure 26.3%; Homebrew 25.7%; Vite 25.4%; Google Cloud 24.6%; Make 23.2% — [SO Survey 2025 Technology](https://survey.stackoverflow.co/2025/technology)
- Shells as a "language": Bash/Shell 51.3% and PowerShell 24.6% (SO 2026) — [SO Survey 2026 Technology](https://survey.stackoverflow.co/2026/technology)

### Inferences
- The Docker drop between 2025 and 2026 (71% to 59%) may partly come from the changed question or base. Treat it with caution rather than as a real decline.

### Gaps
- No primary survey figures on terminal emulators (Windows Terminal, iTerm2, Warp, Ghostty).
- For 2026, only admired/desired values are available for Homebrew, Make, Vite and Terraform, not usage values.

## AI coding tools: adoption and trust

### Takeaway
In 2026 AI is standard. 68% of professional developers use AI coding agents daily (JetBrains 2026, secondary source). Among the AI agents counted in SO 2026, Claude Code (66%) leads GitHub Copilot (59%). Trust stays conditional: in 2025, more developers distrusted AI accuracy (46%) than trusted it (33%). In 2026, 48% trust AI only when they can easily verify the output.

### Cited Findings
- **SO 2026:** 66% use coding agents and 63% use chatbots; 73% of coding assistant users use them daily; 62% view AI at least somewhat positively (71% of daily users) — [SO Blog, 06.10.2026](https://stackoverflow.blog/2026/10/06/the-results-of-the-2026-developer-survey-are-here/)
- **SO 2026, agents used:** Claude Code 66%, GitHub Copilot 59%. Base not stated, apparently users of AI coding agents — [SO Survey 2026 AI](https://survey.stackoverflow.co/2026/ai)
- **SO 2026, LLM providers (n = 11,895):** Anthropic 74.6%; OpenAI 74.3%; Google AI 54.5%; Microsoft 26.4%; DeepSeek 18.9%; Alibaba Qwen 10.1%; Mistral 9.8%; xAI 7.6%; Meta AI 6.3% — [SO Survey 2026 Technology](https://survey.stackoverflow.co/2026/technology)
- **SO 2026 trust:** 48% trust AI when answers are easy to validate; 93% need source attribution to trust AI output; time spent by daily users: 30.9% spend 4+ hours per day (n = 10,926) — [SO Survey 2026 AI](https://survey.stackoverflow.co/2026/ai); [SO Blog](https://stackoverflow.blog/2026/10/06/the-results-of-the-2026-developer-survey-are-here/)
- **SO 2026 tasks:** code in familiar areas 67%; debugging 61%; production deploy/ops 20% — [SO Blog](https://stackoverflow.blog/2026/10/06/the-results-of-the-2026-developer-survey-are-here/)
- **SO 2025 (comparison):** 84% use or plan to use AI (n = 33,662); 47.1% daily (professional devs 50.6%); favorable 59.7%; trust: highly 3.1% / somewhat 29.6% / somewhat distrust 26.1% / highly distrust 19.6% (n = 33,244); AI agents at work used by about 31%, 37.9% don't plan to. Tools used by AI agent users (n = 8,323): ChatGPT 81.7%, GitHub Copilot 67.9%, Gemini 47.4%, Claude Code 40.8%, Microsoft Copilot 31.3% — [SO Survey 2025 AI](https://survey.stackoverflow.co/2025/ai)
- **JetBrains Developer Ecosystem 2026** (more than 15,000 professional developers, May to July 2026): 90% use AI coding agents at least weekly and 68% daily; awareness of Copilot and Claude Code is 79% each, Codex 65%; workplace use: Claude Code about 39% (from about 3% in early 2025), GitHub Copilot 21% (down from about 29 to 31%), Codex about 16% — via [GIGAZINE, 24.08.2026](https://www.gigazine.net/gsc_news/en/20260824-ai-coding-agent-adoption-trends/) (secondary; the primary source [JetBrains Research Blog](https://blog.jetbrains.com/research/2026/08/ai-coding-agent-adoption-2026/) returned 403, **unverified in primary**)
- **Pragmatic Engineer AI Tooling 2026** (906 readers, 27.01. to 17.02.2026): 95% use AI at least weekly; 55% regularly use agents; among agent users, Claude Code 71%, Copilot 46%, Cursor 39%; most-loved tool: Claude Code 46%, Cursor 19%, Copilot 9%; 70% use 2 to 4 tools at once; Copilot leads at companies with 10,000+ employees (56%) — [Pragmatic Engineer](https://newsletter.pragmaticengineer.com/p/ai-tooling-2026)
- Octoverse 2025: nearly 80% of new GitHub developers use Copilot in their first week — [GitHub Octoverse 2025](https://blog.github.com/news-insights/octoverse/octoverse-a-new-developer-joins-github-every-second-as-ai-leads-typescript-to-1/)

### Inferences
- Between 2025 and 2026 the market has clearly shifted from autocomplete and chat (ChatGPT, Copilot) to agentic tools, led by Claude Code. Three independent surveys (SO, JetBrains, Pragmatic Engineer) agree that Claude Code is ahead of Copilot. In large enterprises, Copilot stays strong.
- Pragmatic Engineer is a self-selected newsletter audience (n = 906), so it is not representative.

### Gaps
- SO 2026 does not give an exact base for "Claude Code 66% / Copilot 59%". There are no 2026 SO figures for Cursor as an agent, Codex or Gemini CLI.
- No highly/somewhat trust split for 2026 was found.
- No primary JetBrains figures for Cursor or Gemini.

## Collaboration/project tools (Jira, Confluence, Notion, Slack, Teams)

### Takeaway
Atlassian dominates: Jira 46.4% and Confluence 32.8% in SO 2025. In the 2026 knowledge management question, Confluence reaches 55.2%. Notion is at about 17 to 19%. For communication tools I could only verify Discord (38.9%) and public Slack (15.7%), both SO 2025 community platform figures.

### Cited Findings
- SO 2025: Jira 46.4%; Confluence 32.8%; Notion 16.5%; Obsidian 16.1%; Miro 14.3%; Trello 13.7% (n = 30,065) — [SO Survey 2025 Technology](https://survey.stackoverflow.co/2025/technology)
- SO 2026, knowledge management (n = 9,142): Confluence 55.2%; Notion 18.6% — [SO Survey 2026 Technology Data](https://survey.stackoverflow.co/2026/technology/data)
- SO 2025, community/communication platforms (n = 30,190): Discord 38.9%; Slack (public) 15.7% — [SO Survey 2025 Technology](https://survey.stackoverflow.co/2025/technology)

### Inferences
- The SO 2025 Discord and Slack figures cover community platforms, not workplace chat. They do not measure internal Slack or Teams use.

### Gaps
- No verified usage shares for Slack or Microsoft Teams as workplace communication tools (2025/2026). The page was truncated and the 2026 category was not visible.
- SO 2026 figures for Jira were not found.

## Most used programming languages

### Takeaway
JavaScript leads (62%, SO 2026), followed by a near tie at about 58% for SQL, HTML/CSS and Python. On GitHub, TypeScript has been number one by monthly contributors since August 2025.

### Cited Findings
- **SO 2026 (n = 14,099):** JavaScript 62.0%; SQL 58.4%; HTML/CSS 58.2%; Python 58.0%; Bash/Shell 51.3%; TypeScript 43.8%; Java 27.6%; C# 27.1%; PowerShell 24.6%; C++ 24.3%; C 21.8%; Rust 18.0%; PHP 17.7%; Go 16.5%; Kotlin 10.8% — [SO Survey 2026 Technology](https://survey.stackoverflow.co/2026/technology); [Data](https://survey.stackoverflow.co/2026/technology/data)
- SO 2025 for comparison: JavaScript 66%; HTML/CSS 61.9%; SQL 58.6%; Python 57.9%; Bash 48.7%; TypeScript 43.6%; Java 29.4%; C# 27.8% — [SO Survey 2025 Technology](https://survey.stackoverflow.co/2025/technology)
- **Octoverse 2025:** TypeScript #1 (August 2025) with about 2.64 million monthly contributors (+66.6% YoY), about 42,000 ahead of Python (about 2.6 million, +48%); JavaScript about 2.15 million — [GitHub Octoverse 2025](https://blog.github.com/news-insights/octoverse/octoverse-a-new-developer-joins-github-every-second-as-ai-leads-typescript-to-1/)

### Inferences
- The SO 2026 blog says Rust is "12th"; the data page shows Rust at #12 with 18.0%, so the two are consistent. SQL passed HTML/CSS in 2026.

### Gaps
- No primary JetBrains 2026 language figures (403).
- No verified OS figures (Windows, macOS, Linux) for 2025/2026.
