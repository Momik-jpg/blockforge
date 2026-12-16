# Wichtigste Tools für Web-Entwickler (Frontend/Full-Stack), Stand Dezember 2026

Research date: 2026-12-15. Primary sources: Stack Overflow Developer Survey 2026 (published 6 Oct 2026), State of JavaScript 2025 (fielded 24 Sep to 10 Nov 2025, 13,002 responses, published Feb 2026), State of CSS 2025, and W3Techs (live data, 15 Dec 2026). No State of JS 2026 results were found as of this date, so State of JS 2025 is the latest edition.

Methodology warning for the report writer: Stack Overflow (SO) percentages describe all developers, so the base is broad. State of JS (SoJS) percentages describe a self-selected JavaScript audience. Never compare SO and SoJS numbers directly. SoJS per-tool usage percentages appear only in interactive charts. The official numbers I could extract as text are the award figures. Some other SoJS figures came from secondary write-ups and are labeled that way.

## Languages: JavaScript vs TypeScript

### Takeaway
In 2026, JavaScript is still the most-used language overall at 62% in SO 2026. TypeScript is at 43.8%. Inside the JavaScript ecosystem, TypeScript is now the default: in SoJS 2025, 40% write only TypeScript and 6% write only plain JavaScript (these two figures come from a secondary source).

### Cited Findings
- SO 2026 (all respondents): JavaScript 62.0% (8,742), HTML/CSS 58.2% (8,212), TypeScript 43.8% (6,171). — [SO Survey 2026 Technology](https://survey.stackoverflow.co/2026/technology)
- SO 2026: JavaScript is #1 at 62%. SQL, HTML/CSS and Python are each about 58%, and SQL moved past HTML/CSS into second place. More than 30,000 people took part. — [Stack Overflow Blog, 6 Oct 2026](https://stackoverflow.blog/2026/10/06/the-results-of-the-2026-developer-survey-are-here/)
- SO 2025, for comparison (all / professional): JavaScript 66% / 68.8%, HTML/CSS 61.9% / 63%, TypeScript 43.6% / 48.8% (n = 31,771 all). — [SO Survey 2025 Technology](https://survey.stackoverflow.co/2025/technology)
- SoJS 2025: 40% of respondents use TypeScript exclusively (34% in 2024, 28% in 2022). 6% use only plain JavaScript. — [InfoQ, Mar 2026](https://www.infoq.com/news/2026/03/state-of-js-survey-2025); [daleseo.com](https://daleseo.com/state-of-js-2025/) adds that on average 77% of respondents' code is TypeScript (secondary source, unverified against the official chart)
- SoJS 2025: In the missing-features question, 55% chose static typing. About 28% named the lack of static typing as their main pain point. — summarized from [@IT (Japanese)](https://atmarkit.itmedia.co.jp/ait/articles/2603/11/news053.html) (secondary source)

### Inferences
- TypeScript is effectively the standard for professional web work. The 43.8% in SO understates this because SO includes non-web developers.

### Gaps
- The SO 2026 page I extracted gave no professional-developer split for 2026.

## Frontend frameworks and meta-frameworks

### Takeaway
React clearly leads among UI libraries (SO 2026: 41.5%). Next.js is the dominant meta-framework (SO 2026: 20.6%). Its satisfaction is falling, while Astro and Svelte have the highest "admired" values.

### Cited Findings
- SO 2026, web frameworks and technologies (all, n = 10,281), shown as used / desired / admired: Node.js 46.4 / 24.1 / 46.1. React 41.5 / 24.2 / 46.7. Next.js 20.6 / 11.4 / 39.3. ASP.NET Core 19.9 / 13.8 / 58.0. jQuery 19.7 / 6.7 / 26.6. Vue.js 17.2 / 13.4 / 47.2. Angular 16.0 / 10.4 / 42.1. Express 15.6 / 8.0 / 39.8. Svelte 7.8 / 9.9 / 59.4. Astro 6.2 / 6.6 / 58.8. Nuxt.js 4.4 / 3.9 / 46.5. — [SO Survey 2026 Technology data](https://survey.stackoverflow.co/2026/technology/data)
- SO 2025, for comparison (all): Node.js 48.7%, React 44.7%, jQuery 23.4%, Next.js 20.8%, Express 19.9%, ASP.NET Core 19.7%, Angular 18.2%, Vue.js 17.6%, Svelte 7.2%, Astro 4.5%, Nuxt 4.0%. — [SO Survey 2025 Technology](https://survey.stackoverflow.co/2025/technology)
- SoJS 2025: front-end usage rankings were unchanged year over year, except that Alpine.js and HTMX swapped places. Solid has had the highest satisfaction for five years running (about 10% usage). Only Solid and Preact gained interest. Respondents have used 2.6 frameworks on average. Front-end happiness averaged 3.7 out of 5. React is the most frequently named pain point. — [SoJS 2025 Front-end Frameworks](https://2025.stateofjs.com/en-US/libraries/front-end-frameworks/)
- SoJS 2025: React usage 83.6%. Next.js usage 59%, with 21% positive and 17% negative sentiment. — [InfoQ](https://www.infoq.com/news/2026/03/state-of-js-survey-2025) (secondary source, not verified in the official chart)
- SoJS 2025 meta-frameworks: Astro has the top satisfaction ranking, with a 39-point satisfaction gap over Next.js. Next.js keeps gaining usage while losing satisfaction. "Next.js issues" was the top pain point (302 answers). TanStack Start was the top write-in (235 mentions). React Router had 29 write-ins. 3,485 respondents use no meta-framework. — [SoJS 2025 Meta-Frameworks](https://2025.stateofjs.com/en-US/libraries/meta-frameworks/)
- SoJS 2025 Most Commented Library: Next.js (69 comments), webpack (59), React (51). — [SoJS 2025 Awards](https://2025.stateofjs.com/en-US/awards/)

### Inferences
- React plus Next.js is the de facto standard stack. Svelte and Astro are small but well loved, with the highest admired scores among the frontend options in SO 2026.
- Angular and jQuery are slowly losing usage, comparing SO 2025 with SO 2026.

### Gaps
- No exact official SoJS 2025 usage percentages for Vue, Angular, Svelte, Nuxt, SvelteKit or Remix (interactive charts only).
- No figures for Remix/React Router v7 in SO.

## Build tools, runtimes and package managers

### Takeaway
Vite has caught up with webpack and is clearly more popular. SO 2026 has Vite at 28.1% vs webpack at 14.7%. SoJS 2025 has Vite at 98% satisfaction. npm remains the default package manager, pnpm is growing, and Node.js dominates runtimes, with Bun climbing.

### Cited Findings
- SO 2026, tools (all, n = 10,889), shown as used / desired / admired: Docker 59.1 / 38.4 / 58.9. npm 54.6 / 21.7 / 37.9. Vite 28.1 / 18.1 / 56.5. pnpm 19.0 / 11.3 / 49.3. Yarn 16.7 / 5.6 / 27.3. Webpack 14.7 / 4.1 / 21.7. Bun 8.7 / 6.8 / 45.3. — [SO Survey 2026 Technology data](https://survey.stackoverflow.co/2026/technology/data)
- SO 2025, for comparison (all): npm 56.8%, Vite 25.4%, Yarn 21.1%, Webpack 18.4%, pnpm 13.4%, Bun 5.5%. — [SO Survey 2025 Technology](https://survey.stackoverflow.co/2025/technology)
- SoJS 2025 awards (official): Highest Satisfaction went to Vite (98%), Vitest (97%) and Hono (95%). Most Adopted (year-over-year usage growth) went to Vitest (+14), Playwright (+14) and Turbopack (+9). Highest Interest went to Vitest (83%), Rolldown (80%) and Playwright (76%). Most Write-Ins went to fnm (319), TanStack Start (235) and oxlint (123). — [SoJS 2025 Awards](https://2025.stateofjs.com/en-US/awards/)
- Secondary sources on SoJS 2025 build tools disagree:
  - InfoQ: Vite 84% usage and 98% satisfaction. webpack 87% usage, with satisfaction falling from 36% (2024) to 26%. Turbopack 28% usage. Rolldown rose from 1% to 10%. — [InfoQ](https://www.infoq.com/news/2026/03/state-of-js-survey-2025)
  - Strapi: Vite 84.4%, webpack 86.4%. Vite sentiment 56% positive and 1% negative. webpack 14% positive and 37% negative. — [Strapi blog](https://strapi.io/blog/state-of-javascript-2025-key-takeaways)
  - These secondary sources contradict each other in detail, so treat their numbers as unverified.
- SoJS 2025 runtimes, per InfoQ: Node.js 90%, Bun 21%, Deno 11%. — [InfoQ](https://www.infoq.com/news/2026/03/state-of-js-survey-2025) (secondary source, unverified)

### Inferences
- Vite is the standard build tool for new projects, and webpack is mainly legacy. Turbopack is growing alongside Next.js.
- pnpm grew from 13.4% to 19.0% between SO 2025 and SO 2026 and has now passed Yarn (16.7%).

### Gaps
- No reliable Rspack figure in either survey (not found).
- Deno does not appear in the SO 2026 tool data I extracted.

## CSS approaches and component libraries

### Takeaway
Tailwind CSS is the most-used CSS framework in State of CSS 2025, and Sass remains the most-used preprocessor, though preprocessor use is slowly declining. I found no reliable percentages for either.

### Cited Findings
- State of CSS 2025 was fielded 1 Jun to 15 Jul 2025, with 5,506 responses (run by Devographics). — [State of CSS 2025](https://2025.stateofcss.com/en-US/usage/) (dates and count via the search summary)
- State of CSS 2025: Tailwind leads the framework rankings, though many respondents use custom or in-house frameworks. 47% of respondents either use no framework or skipped the question. Sass is still the #1 preprocessor, but preprocessor use overall is declining. — [State of CSS 2025 Other Tools](https://2025.stateofcss.com/en-US/other-tools/) (via search snippets; raw counts of 2,041 and 2,434 could not be matched to labels, so unverified)

### Inferences
- Utility-first CSS (Tailwind) combined with native CSS features (nesting, custom properties) is replacing preprocessors and runtime CSS-in-JS.

### Gaps
- No exact Tailwind or Sass percentages, and no CSS-in-JS figures (styled-components, Emotion) for 2025/2026. The official tools page returned 404 and the charts are interactive.
- No primary survey figures for shadcn/ui. It would be covered in State of React 2025 or State of CSS, which I did not retrieve.

## Testing and linting/formatting

### Takeaway
Vitest and Playwright are the fastest-growing testing tools (SoJS 2025: +14 points each, the largest growth of any tool). Jest is still the most widely used but is losing satisfaction. I found no reliable figures for linting and formatting tools.

### Cited Findings
- SoJS 2025: Vitest +14 and Playwright +14 in usage growth, the top two Most Adopted. Vitest has 97% satisfaction and the highest interest (83%). Playwright has 76% interest. — [SoJS 2025 Awards](https://2025.stateofjs.com/en-US/awards/)
- SoJS 2025 testing page: Jest is still the most-used testing tool but has lost some satisfaction, and Vitest is climbing quickly. — [SoJS 2025 Testing](https://2025.stateofjs.com/en-US/libraries/testing/) (via search snippet)
- oxlint was the third-most-frequent write-in in SoJS 2025 (123 mentions). — [SoJS 2025 Awards](https://2025.stateofjs.com/en-US/awards/)
- A third-party claim gives Playwright 91% satisfaction. — [qaskills.sh](https://qaskills.sh/blog/state-of-js-2025-testing-frameworks-results) (unverified)

### Inferences
- The modern standard is Vitest for unit tests and Playwright for end-to-end tests. Jest and Cypress remain mostly in existing projects.

### Gaps
- No exact usage percentages for Jest, Vitest, Playwright or Cypress (interactive charts only).
- No primary 2025/2026 figures for ESLint, Prettier or Biome.

## Hosting and deployment

### Takeaway
AWS is the most-used cloud platform (SO 2026: 41.8%). Cloudflare (24.6%) has caught up with Azure and Google Cloud and is the most admired of the large platforms (53.2%). Vercel (10.7%) and Netlify (5.6%) are niche frontend hosts.

### Cited Findings
- SO 2026, cloud (all, n = 10,889), shown as used / desired / admired: AWS 41.8 / 24.1 / 45.8. Azure 25.1 / 13.7 / 43.2. Cloudflare 24.6 / 16.7 / 53.2. Google Cloud 24.5 / 13.9 / 42.6. Vercel 10.7 / 5.7 / 39.2. Netlify 5.6 / 3.2 / 38.9. — [SO Survey 2026 Technology data](https://survey.stackoverflow.co/2026/technology/data)
- SO 2025, for comparison (all): AWS 43.3%, Azure 26.3%, Google Cloud 24.6%, Cloudflare 20.1%, Vercel 10.6%, Netlify 5.9%. — [SO Survey 2025 Technology](https://survey.stackoverflow.co/2025/technology)

### Inferences
- Cloudflare grew from 20.1% to 24.6% between SO 2025 and SO 2026, the strongest growth among the cloud platforms.

### Gaps
- No platform-specific data on frontend hosting market share (for example, how many sites run on Vercel).

## CMS and no-code website builders (W3Techs)

### Takeaway
WordPress runs 37.6% of all websites and holds 57.2% of the CMS market (W3Techs, 15 Dec 2026). Wix (4.1%) and Webflow (0.8%) are far behind. Shopify is the second-largest CMS (5.6% of all websites).

### Cited Findings
- W3Techs, 15 Dec 2026, shown as % of all websites / CMS market share: no CMS 34.2 / not applicable. WordPress 37.6 / 57.2. Shopify 5.6 / 8.5. Wix 4.1 / 6.2. Squarespace 2.4 / 3.6. Joomla 1.0 / 1.5. Webflow 0.8 / 1.2. Drupal 0.6 / 0.9. — [W3Techs CMS Overview](https://w3techs.com/technologies/overview/content_management)

### Inferences
- About two thirds of websites use an identifiable CMS. WordPress alone holds more than half of that market.

### Gaps
- None for the core figures. W3Techs updates daily, so the values can change slightly.
