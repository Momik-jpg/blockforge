# Other application development areas (backend/API, desktop, game dev, DevOps/cloud), as of December 2026

Method note: Only built-in WebSearch/WebFetch were used. Main primary sources were the Stack Overflow Developer Survey 2026 (published 6 Oct 2026, data page fetched directly), the SO 2025 survey, the JetBrains Developer Ecosystem 2025 and State of GameDev 2025, the GDC State of the Game Industry (Jan 2026 and Nov 2026 editions), the CNCF Annual Cloud Native Survey 2025 (published Jan 2026), and Postman State of the API 2025. SO 2026 figures are "used for extensive development work in the past year" among respondents to that question. Note that the SO 2026 bases are much smaller than in 2025 (about 10–14k per question vs. 24–32k), so year-over-year differences of a few points should be read with caution.

## Backend: frameworks, API tools, languages

### Takeaway
In 2026, ASP.NET Core (19.9%) and FastAPI (18.5%) are the most-used backend web frameworks in the Stack Overflow survey. Express (15.6%) and Spring Boot (12.8%) follow, and Express dropped compared with 2025. Postman dominates API tooling (32.6% in SO 2026; Bruno 0.6%). REST is near-universal (93%, Postman 2025). Among backend languages, Python (58%), Java (27.6%), C# (27.1%), Go (16.5%) and Rust (18.0%) are the main options.

### Cited Findings
- SO 2026, web frameworks (base n=10,281): ASP.NET Core 19.9% (2,045), FastAPI 18.5% (1,903), Express 15.6% (1,604), Spring Boot 12.8% (1,314), Flask 12.5% (1,284), Django 11.3% (1,160), Laravel 7.6% (785), NestJS 5.8% (600) — [SO Survey 2026 data](https://survey.stackoverflow.co/2026/technology/data)
- SO 2025, web frameworks (all / professional; base 23,678 / 19,460): Express 19.9% / 20.3%, ASP.NET Core 19.7% / 21.3%, FastAPI 14.8% / 15.1%, Spring Boot 14.7% / 15.6%, Flask 14.4% / 13.2%, Django 12.6% / 11.7%, Laravel 8.9% / 9.3%, NestJS 6.7% / 7.4% — [SO Survey 2025 Technology](https://survey.stackoverflow.co/2025/technology)
- SO 2026, languages (base n=14,099): JavaScript 62.0%, Python 58.0%, TypeScript 43.8%, Java 27.6%, C# 27.1%, Rust 18.0%, Go 16.5% — [SO Survey 2026 data](https://survey.stackoverflow.co/2026/technology/data); [SO Survey 2026 Technology](https://survey.stackoverflow.co/2026/technology)
- SO 2025, languages (all / professional): JavaScript 66% / 68.8%, Python 57.9% / 54.8%, TypeScript 43.6% / 48.8%, Java 29.4% / 29.6%, C# 27.8% / 29.9%, C++ 23.5% / 21.8%, Go 16.4% / 17.4%, Rust 14.8% / 14.5% — [SO Survey 2025](https://survey.stackoverflow.co/2025/technology)
- SO 2025: ".NET 8+" at 19.2% (all) and 20.7% (professional), from the tags section — [SO Survey 2025](https://survey.stackoverflow.co/2025/technology)
- SO 2026, code-testing tools question (n=10,604): Postman/Newman 32.6% (3,453), Bruno 0.6% (60). Insomnia was not found in the fetched data — [SO Survey 2026 data](https://survey.stackoverflow.co/2026/technology/data)
- Postman State of the API 2025 (over 5,700 respondents): REST 93%, webhooks 50%, WebSockets 35%, GraphQL 33%. 82% of organizations are at least partly API-first and 25% fully API-first. 89% use GenAI, but only 24% design APIs for AI agents — [Postman State of API 2025](https://www.postman.com/state-of-api/2025/); [Business Wire press release](https://www.businesswire.com/news/home/20251008162423/en)
- Postman 2025, API gateways: AWS API Gateway 47%, Azure 26%. 31% use multiple gateways. 60% version their APIs — [Postman State of API 2025](https://www.postman.com/state-of-api/2025/)

### Inferences
- The backend top group is fragmented: no framework is above about 20%. The pattern is .NET (ASP.NET Core) in the enterprise and Microsoft world, Python (FastAPI, Flask, Django) growing on the back of AI/data backends, Node (Express, NestJS), and Java (Spring Boot). FastAPI rose from 14.8% to 18.5% between SO 2025 and 2026 while Express fell from 19.9% to 15.6%. This is consistent with Python-based AI backends, but the smaller 2026 base should be kept in mind.
- Postman is the de facto standard for API testing. Bruno is a niche tool in the SO 2026 data (0.6%), although it gets a lot of attention.

### Gaps
- No primary figure on OpenAPI/Swagger adoption was found. The Postman 2025 page recommends OpenAPI but gives no percentage.
- Insomnia usage was not found in SO 2026 or in the Postman report.
- SO 2026 professional-only breakdowns were not extracted.

## Desktop: Visual Studio, .NET (WPF/WinUI/MAUI/Avalonia), Electron, Tauri, Qt, JavaFX

### Takeaway
Reliable 2025/2026 usage figures for desktop UI frameworks are scarce. The fetched SO pages show none of Electron, Tauri, Qt, WPF or MAUI. What can be shown is the IDE side: Visual Studio has 27.6% (SO 2026) and Rider 7.0%.

### Cited Findings
- SO 2026, development environments (n=13,193): VS Code 70.9% (9,350), Visual Studio 27.6% (3,643), IntelliJ IDEA 24.3% (3,201), Rider 7.0% (924) — [SO Survey 2026 data](https://survey.stackoverflow.co/2026/technology/data)
- SO 2026: Notepad++ at 27.8%, just ahead of Visual Studio, which puts Visual Studio in third place (secondary report) — [Visual Studio Magazine (search snippet only, page returned 403)](https://visualstudiomagazine.com/articles/2026/10/06/stack-overflow-2026-survey-vs-code-leads-visual-studio-takes-third.aspx)
- SO 2025, IDEs (all / professional): VS Code 75.9% / 76.2%, Visual Studio 29% / 29.7%, IntelliJ IDEA 27.1% / 28.4%, Rider 7.1% / 7.8% — [SO Survey 2025](https://survey.stackoverflow.co/2025/technology)
- State of JS 2024, mobile/desktop: Tauri stands out at the top of the retention chart, and the survey notes Tauri seems to be used in the workplace mainly by less experienced developers. Usage percentages could not be extracted — [State of JS 2024 mobile_desktop](https://2024.stateofjs.com/en-US/libraries/mobile_desktop/)

### Inferences
- In practice, desktop development is split into a .NET line (Visual Studio plus WPF/WinForms/WinUI/MAUI/Avalonia), a web-tech line (Electron, Tauri) and a C++ line (Qt). This is based on general knowledge and is unverified with figures.

### Gaps
- No figures were found for Electron, Tauri, Qt, WPF, WinUI, .NET MAUI, Avalonia or JavaFX. The "other frameworks and libraries" section of SO 2025/2026 did not appear in the fetched content. The State of JS 2025 page returned 404.
- No vendor figures (e.g., GitHub stars, NuGet downloads) were collected.

## Game development: engine share and tools

### Takeaway
Unreal Engine leads, but by a shrinking margin. In the GDC November 2026 survey it was at 35%, with Unity at 28% and in-house engines at 23%. Among AAA studios, in-house engines overtook Unreal (53% vs. 41%). Godot is growing among new indie studios (14%). Blender is the most-used 3D tool among indie and hobby developers (about 47%), and Rider is strong among indie developers (50%, from a JetBrains vendor survey).

### Cited Findings
- GDC State of the Game Industry, January 2026 (over 2,300 respondents), primary engine: Unreal 42%, Unity 30%. Unreal is higher at AA (59%) and AAA (47%). 54% of older indie studios use Unity. Godot is at 11% among newer indie developers — [GDC 2026 report article](https://gdconf.com/article/gdc-2026-state-of-the-game-industry-reveals-impact-of-layoffs-generative-ai-and-more/)
- GDC January 2026: in-house/proprietary engines 19% and Godot 5% overall (secondary figures; the GDC page itself shows no overall figure for these). One aggregator gives about 8% for Godot, a conflict — [Game World Observer / search summary](https://gameworldobserver.com/?p=29524); [GDC article](https://gdconf.com/article/gdc-2026-state-of-the-game-industry-reveals-impact-of-layoffs-generative-ai-and-more/)
- GDC "State of the Game Industry: November 2026" (published 12 Nov 2026; over 2,600 respondents, 69 countries, ±3%, surveyed mid-August to 11 Sep 2026): overall Unreal 35%, Unity 28%, in-house 23%. AAA: in-house 53% (prior year 44%), Unreal 41% (prior year 47%). Godot is at 14% among newly founded indie studios. GDC defines "in-house" loosely and notes possible sample differences. Secondary source; the GDC original was not fetched — [AUTOMATON, 13 Nov 2026](https://automaton-media.com/articles/newsjp/20261113-479125/)
- GDC January 2026, other tools: 36% use GenAI tools. Among LLM users, ChatGPT 74%, Gemini 37%, Copilot 22%. 28% develop for Steam Deck — [GDC article](https://gdconf.com/article/gdc-2026-state-of-the-game-industry-reveals-impact-of-layoffs-generative-ai-and-more/)
- JetBrains State of GameDev 2025 (vendor survey; multiple answers allowed; AAA / mid-size-indie / hobbyist): Unity 64/63/57%, Unreal 55/38/28%, Godot 19/18/31%, custom C++ engine 19/8/9%. IDEs: Visual Studio 60/26/23%, VS Code 58/30/43%, Rider 39/50/27%. Languages: C# 40%, C++ 29%, Python 19%. 3D: Blender 43/47/47%, Maya 43/20/5% — [JetBrains State of GameDev 2025](https://lp.jetbrains.com/the-state-of-gamedev-2025/)

### Inferences
- The GDC and JetBrains figures differ a lot because they measure different things: GDC asks for the primary engine and has a stronger AAA share, while JetBrains asks for any engine used and its JetBrains/Rider-heavy sample favours Unity and C#. The JetBrains Rider figures are probably skewed by the vendor's own audience.
- A typical toolchain is Unreal (C++/Blueprints) or Unity (C#), Visual Studio or Rider, and Blender/Maya. Godot is gaining among new indie studios.

### Gaps
- No Steam or itch.io engine statistics were fetched. GameDiscoverCo ("How's PC game engine usage changing") turned up in search but was not read.
- The original GDC November 2026 report was not fetched directly, so its figures are secondary (AUTOMATON).

## DevOps/cloud: AWS/Azure/GCP, GitHub Actions, Kubernetes, Terraform/OpenTofu, monitoring

### Takeaway
AWS clearly leads: 41.8% in SO 2026 (Azure 25.1%, GCP 24.5%, Cloudflare 24.6%) and 43% in JetBrains 2025. Docker (59.1%) and Kubernetes (26.0%) are standard; 82% of container users run Kubernetes in production (CNCF 2025). Terraform (18.3%) far outweighs OpenTofu (3.6%). GitHub Actions is the leading CI tool. Grafana leads monitoring among API teams (36%).

### Cited Findings
- SO 2026, cloud development question (n=10,889): AWS 41.8% (4,549), Azure 25.1% (2,737), Google Cloud 24.5% (2,663), Cloudflare 24.6% (2,680) — [SO Survey 2026 data](https://survey.stackoverflow.co/2026/technology/data)
- SO 2026, same base: Docker/Docker Compose 59.1% (6,440), Kubernetes 26.0% (2,836), Terraform 18.3% (1,998), Ansible 12.0% (1,302), OpenTofu 3.6% (388) — [SO Survey 2026 data](https://survey.stackoverflow.co/2026/technology/data)
- SO 2025 (all / professional; base 24,473 / 20,070): AWS 43.3% / 45.9%, Azure 26.3% / 27.2%, Google Cloud 24.6% / 24.3%, Cloudflare 20.1% / 19.7%, Docker 71.1% / 73.8%, Kubernetes 28.5% / 30.1%, Terraform 17.8% / 18.7% — [SO Survey 2025](https://survey.stackoverflow.co/2025/technology)
- JetBrains Developer Ecosystem 2025 (24,534 respondents, April–June 2025): AWS 43%, GCP 22%, Azure 22%, Alibaba Cloud 13%, DigitalOcean 7%, Huawei Cloud 5% (search snippet of the primary page) — [JetBrains State of Developer Ecosystem 2025](https://blog.jetbrains.com/research/2025/10/state-of-developer-ecosystem-2025/); [AWS Insider](https://awsinsider.net/articles/2025/10/20/aws-swamps-gcp-azure-among-developers-in-ecosystem-report.aspx)
- JetBrains/TeamCity "State of CI/CD 2025": GitHub Actions 62% for personal projects and 41% in organizations. GitLab CI is at 24% personal / 34% org, Jenkins at 14% / 31% (sample of 805; GitLab and Jenkins figures only from secondary Japanese coverage; blog page returned 403) — [JetBrains TeamCity blog](https://blog.jetbrains.com/teamcity/2025/10/the-state-of-cicd/); [ITmedia @IT](https://atmarkit.itmedia.co.jp/ait/articles/2510/14/news037.html)
- Postman State of the API 2025: CI/CD with GitHub Actions 54%, AWS DevOps 34%, Azure DevOps 29%; 75% use CI/CD pipelines. Monitoring: Grafana 36%, Sentry 20%, Elastic 20%; 17% have no monitoring — [Postman State of API 2025](https://www.postman.com/state-of-api/2025/)
- CNCF Annual Cloud Native Survey 2025 (628 respondents, September 2025, published 20 Jan 2026): 82% of container users run Kubernetes in production (66% in 2023). 66% of organizations use Kubernetes for GenAI workloads. 10% are in early stages or not using cloud native — [CNCF announcement](https://www.cncf.io/announcements/2026/01/20/kubernetes-established-as-the-de-facto-operating-system-for-ai-as-production-use-hits-82-in-2025/); [CNCF report](https://www.cncf.io/reports/the-cncf-annual-survey-2025/)

### Inferences
- The cloud ranking is stable across 2025 and 2026: AWS is about 1.7x Azure, and Azure and GCP are close together. Cloudflare has caught up with GCP in SO 2026.
- OpenTofu at 3.6% is clearly behind Terraform at 18.3%, about one fifth of its usage. That is its first measurable showing, but not a breakthrough.
- Docker's drop from 71.1% to 59.1% is likely due largely to a changed question and base in SO 2026, which is not verified.

### Gaps
- No primary figures for Prometheus, Datadog or OpenTelemetry were found. Grafana appears only in the Postman sample.
- The GitHub Actions share in SO 2026 was not found in the fetched data.
- The original PDF of the CNCF 2025 survey was not fetched, so there are no tool details such as Helm, Argo CD or Prometheus.
