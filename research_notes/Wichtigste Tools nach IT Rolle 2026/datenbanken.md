# Databases and database tooling for application developers (as of December 2026)

Research date: 2026-12-15. Tools used: built-in WebSearch and WebFetch only. Note: db-engines.com could not be fetched directly (TLS certificate error), so the DB-Engines figures below come from a third-party write-up and are marked as such.

## 1. Most used database systems among developers (with percentages)

### Takeaway
The Stack Overflow Developer Survey 2026 (published in 2026, n = 12,061 database respondents) puts PostgreSQL clearly first at 57.9%, ahead of SQLite (42.1%) and MySQL (35.1%). This continues the 2025 picture (PostgreSQL 55.6%), but SQLite overtook MySQL for second place in 2026.

### Cited Findings
**Stack Overflow Developer Survey 2026, databases, "used for extensive development in the past year", all respondents (n = 12,061)**, from https://survey.stackoverflow.co/2026/technology/data (published 2026; DevOps Digest reported on it on 16 Oct 2026):

| Database | Used 2026 | Desired | Admired |
|---|---|---|---|
| PostgreSQL | 57.9% | 43.9% | 62.3% |
| SQLite | 42.1% | 28.8% | 56.4% |
| MySQL | 35.1% | 15.3% | 38.2% |
| Redis | 28.3% | 20.5% | 51.0% |
| Microsoft SQL Server | 27.1% | 12.6% | 41.8% |
| MariaDB | 20.3% | 10.8% | 43.3% |
| MongoDB | 19.0% | 11.4% | 38.5% |
| Elasticsearch | 14.8% | 9.8% | 35.5% |
| Oracle | 9.4% | 4.1% | 31.5% |
| DynamoDB | 9.3% | 5.8% | 37.5% |
| Supabase | 7.7% | 5.8% | 41.3% |
| BigQuery | 6.7% | 5.0% | 40.0% |
| DuckDB | 5.7% | 6.7% | 50.6% |
| Valkey | 5.0% | 5.7% | 56.2% |
| Cloud Firestore | 4.8% | 2.8% | 34.0% |
| Snowflake | 4.5% | 3.8% | 35.8% |
| Cosmos DB | 4.3% | 3.2% | 35.5% |
| Firebase Realtime Database | 4.2% | 3.0% | 38.7% |
| ClickHouse | 3.6% | 4.1% | 50.6% |
| Neo4j | 2.8% | 3.4% | 40.4% |
| Cassandra | 2.5% | 3.8% | 30.0% |
| CockroachDB | 1.0% | 2.1% | 40.2% |

- Source for the table: [Stack Overflow Developer Survey 2026 – Technology data](https://survey.stackoverflow.co/2026/technology/data). Top 10 with absolute counts (PostgreSQL 6,984; SQLite 5,083; MySQL 4,235; Redis 3,414; SQL Server 3,270) — [SO 2026 Technology](https://survey.stackoverflow.co/2026/technology)
- 2026 SO survey: 73.3% (11,910) of respondents said they "used a database for storage, querying, deployment" — [SO 2026 Technology](https://survey.stackoverflow.co/2026/technology)
- Secondary confirmation: "PostgreSQL leads … 58% … SQLite 42% … MySQL 35%" for the SO 2026 survey, article dated 16 Oct 2026 — [DevOps Digest](https://devopsdigest.com/developers-positive-about-ai-trust-remains-conditional)
- **Stack Overflow Developer Survey 2025 (previous year), all respondents / professional developers** (database question n = 26,083): PostgreSQL 55.6% / 58.2%; MySQL 40.5% / 39.6%; SQLite 37.5% / 36.9%; MS SQL Server 30.1% / 30.9%; Redis 28.0% / 30.7%; MongoDB 24.0% / 24.3%; MariaDB 22.5% / 21.7%; Elasticsearch 16.7% / 17.8%; Oracle 10.6% / 10.4%; DynamoDB 9.8% / 10.8%; BigQuery 6.5%; Supabase 6.0% / 6.1%; Cloud Firestore 5.7%; H2 5.0%; Firebase Realtime DB 5.0% / 4.7% — [SO 2025 Technology](https://survey.stackoverflow.co/2025/technology)
- PostgreSQL was the most admired database four years in a row (2022–2025), per EDB (vendor) — [EDB blog](https://enterprisedb.com/blog/postgresqls-incredible-trip-top-developers-0)
- JetBrains DataGrip UX survey (Aug 2025, DataGrip users only, not representative of all developers): PostgreSQL 66%, MySQL 50%, SQL Server 30%, MariaDB 24%, SQLite 22%, MongoDB 20%, Redis 19%, Oracle 18% — [JetBrains DataGrip blog, Aug 2025](https://blog.jetbrains.com/datagrip/2025/08/04/datagrip-and-database-tools-ux-survey-2-results/) (figures from search snippet; page not fetched directly)

### Inferences
- Between SO 2025 and 2026, PostgreSQL rose (55.6% to 57.9%), SQLite rose (37.5% to 42.1%), and MySQL (40.5% to 35.1%), MongoDB (24.0% to 19.0%) and SQL Server (30.1% to 27.1%) fell. The 2026 sample is much smaller (12,061 vs 26,083 on the database question), so year-over-year comparisons should be treated with caution.
- Newer "developer-loved" systems with high admiration but low usage: DuckDB (admired 50.6%), Valkey (56.2%), ClickHouse (50.6%). Valkey (the Redis fork) already reaches 5.0% usage.

### Gaps
- Professional-developer splits for 2026 were not available in the fetched content (only all respondents).
- The JetBrains State of Developer Ecosystem 2025 database figures could not be retrieved (the "tools-and-trends" subpage returned 404). JetBrains 2025: 24,534 respondents, surveyed April–June 2025 (per search snippet). No database percentages were verified.

## 2. DB-Engines ranking top 10 (latest available month) and trends

### Takeaway
The latest edition found is **November 2026** (the December 2026 edition could not be retrieved; db-engines.com failed with a TLS error). The top 4 are still Oracle, MySQL, SQL Server and PostgreSQL. PostgreSQL is the only top-4 system that is growing and is just 3.84 points behind SQL Server. Databricks (+45.26) and Snowflake (+20.45) are the biggest gainers. **Note: these numbers come from a third-party summary and are not verified against db-engines.com.**

### Cited Findings
DB-Engines ranking, November 2026 (442 systems), per a third-party summary dated 10 Dec 2026 — [x-cmd "The Database Ladder, 2026-11"](https://www.x-cmd.com/blog/261210-database-ladder/) (UNVERIFIED against the primary source):

| Rank | System | Score Nov 2026 | Change vs Nov 2025 |
|---|---|---|---|
| 1 | Oracle | 1096.15 | -143.63 |
| 2 | MySQL | 823.23 | -42.59 |
| 3 | Microsoft SQL Server | 693.53 | -25.34 |
| 4 | PostgreSQL | 689.69 | +38.32 |
| 5 | MongoDB | 366.14 | -5.54 |
| 6 | Snowflake | 218.29 | +20.45 |
| 7 | Databricks | 176.76 | +45.26 |
| 8 | Redis | 163.29 | +18.20 |
| 9 | IBM Db2 | 102.10 | -17.18 |
| 10 | Apache Cassandra | 98.41 | -4.30 |

- Further trends from the same source: 8 of the top 12 lost points; Qdrant +3.33, Milvus +2.66, DuckDB +3.07; vector features now appear in Oracle and PostgreSQL; PostGIS ranks 26th — [x-cmd](https://www.x-cmd.com/blog/261210-database-ladder/) (unverified)
- July 2026 top 6: Oracle, MySQL, SQL Server, PostgreSQL, MongoDB, Snowflake — [HelloGitHub DB-Engines report](https://hellogithub.com/en/report/db-engines) (from search snippet, third party)
- Method note: DB-Engines measures popularity (search interest, job listings, Stack Overflow/social mentions and similar), not installations or market share — [Wikipedia: DB-Engines ranking](https://en.wikipedia.org/wiki/DB-Engines_ranking) (general background, not fetched)

### Inferences
- The gap between "popularity index" (DB-Engines: Oracle #1) and "developer usage" (Stack Overflow: PostgreSQL #1, Oracle 9.4%) is large. Oracle's DB-Engines lead reflects enterprise and job-market weight, not what application developers choose for new projects.
- If the trend continues, PostgreSQL could overtake SQL Server for #3 at DB-Engines in one of the next editions (a projection, not a fact).

### Gaps
- December 2026 DB-Engines numbers: not retrievable (db-engines.com TLS error with WebFetch). The writer should label November 2026 as the latest verified month, or check https://db-engines.com/en/ranking manually.
- Monthly changes (Oct to Nov 2026) are not available in the source.

## 3. GUI/IDE tools (DBeaver, pgAdmin, DataGrip, SSMS, MySQL Workbench, TablePlus)

### Takeaway
I found no reliable, representative 2025/2026 usage percentages for database GUI tools. The Stack Overflow survey 2025/2026 tables did not show DB GUI tools in the fetched content.

### Cited Findings
- DataGrip and Database Tools UX Survey #3 (published 3 Nov 2026): 1,420 respondents, overall CSAT 84.7% (from search snippet; the page returned HTTP 403 when fetched) — [JetBrains DataGrip blog](https://blog.jetbrains.com/datagrip/2026/11/03/datagrip-and-database-tools-user-experience-survey-3-results/)
- JetBrains 2022 already reported a trend away from native DB tools and the command line toward universal tools, "particularly toward DataGrip and DBeaver" (no percentages, 2022) — [JetBrains DevEcosystem 2022 Databases](https://jetbrains.com/lp/devecosystem-2022/databases) (from search snippet)

### Inferences
- Qualitatively, the common tools are: universal GUIs (DBeaver open source, DataGrip commercial, TablePlus), vendor tools (pgAdmin for PostgreSQL, SSMS for SQL Server, MySQL Workbench for MySQL), and IDE-integrated database plugins (JetBrains IDEs, VS Code extensions). This is a qualitative classification without usage figures.

### Gaps
- No primary usage percentages for DBeaver, pgAdmin, SSMS, MySQL Workbench or TablePlus as of 2025/2026. Vendor download/user counts were not checked (call budget).

## 4. ORMs/query builders and migration tools

### Takeaway
In the Node/TypeScript ecosystem, Prisma and Drizzle lead by npm downloads (July 2026: 55.3M vs 48.1M per 30 days; vendor source). No representative survey figures for Entity Framework, Hibernate, SQLAlchemy, Flyway or Liquibase were found.

### Cited Findings
- npm downloads, 30 days ending 5 July 2026 (Prisma post, updated 7 July 2026; vendor source, self-interested): `prisma` 55.3M, `@prisma/client` 50.3M, `drizzle-orm` 48.1M, `kysely` 38.5M, `mongoose` 24.8M, `typeorm` 19.3M, `sequelize` 11.8M — [Prisma blog](https://www.prisma.io/blog/how-prisma-orm-became-the-most-downloaded-orm-for-node-js)
- State of JavaScript 2025: conducted November 2025, published February 2026 (ORM figures not retrieved) — [InfoQ](https://www.infoq.com/news/2026/03/state-of-js-survey-2025) (from search snippet)
- Third-party blogs describe Drizzle as the fastest-growing TypeScript ORM (anecdotal, not citable as a fact) — e.g. [DEV Community](https://dev.to/sameer_saleem/the-great-orm-pivot-why-teams-are-moving-to-drizzle-in-2025-46jc)

### Inferences
- Drizzle is close to Prisma in downloads; the TypeScript ORM landscape is effectively a two-horse race plus Kysely as a query builder. Download counts include CI/transitive installs and do not equal the number of developers.
- By ecosystem, the standard ORMs are Entity Framework Core (.NET), Hibernate/JPA (Java/Spring), SQLAlchemy (Python), plus Flyway and Liquibase for versioned schema migrations (JVM world). This is a qualitative classification without verified usage figures.

### Gaps
- No usage percentages for Entity Framework, Hibernate, SQLAlchemy, Flyway or Liquibase from primary surveys (the SO survey has no ORM question in the fetched content; the JetBrains pages could not be retrieved).
- The State of JS 2025 ORM page (2025.stateofjs.com) returned 404 at the guessed URL.

## 5. Managed DB/BaaS (Supabase, Firebase, Neon, PlanetScale, AWS RDS) and vector databases

### Takeaway
Supabase is the fastest-rising BaaS database in the Stack Overflow survey (2025: 6.0% to 2026: 7.7% as a database; 6.9% as a cloud platform). Firebase remains larger as a cloud platform (11.1% in 2026). AWS dominates cloud overall (41.8%). Dedicated vector databases remain niche in popularity rankings; vector search is increasingly built into existing systems (pgvector/PostgreSQL, Oracle).

### Cited Findings
- SO 2026, cloud platforms (n = 10,889): AWS 41.8% (admired 45.8%), Firebase 11.1% (admired 38.6%), Vercel 10.7%, Supabase 6.9% (admired 45.2%); Neon is not listed in the fetched content — [SO 2026 Technology data](https://survey.stackoverflow.co/2026/technology/data)
- SO 2026, databases: Supabase 7.7%, Cloud Firestore 4.8%, Firebase Realtime DB 4.2%, DynamoDB 9.3%, Cosmos DB 4.3%, Pocketbase 1.1% — [SO 2026 Technology data](https://survey.stackoverflow.co/2026/technology/data)
- SO 2025: Firebase 13.1% (cloud platform), Supabase 5.4% (cloud platform) and 6.0% (database) — [SO 2025 Technology](https://survey.stackoverflow.co/2025/technology)
- DB-Engines Nov 2026: Qdrant +3.33, Milvus +2.66 points year over year; vector DBMS features now part of Oracle and PostgreSQL — [x-cmd](https://www.x-cmd.com/blog/261210-database-ladder/) (unverified secondary source)

### Inferences
- Pinecone, pgvector and other vector stores do not appear in the SO 2026 database list in the fetched content, so their usage among developers is below the survey's reporting threshold or not asked. For application developers, "PostgreSQL + pgvector" is the obvious low-barrier entry point because PostgreSQL is already the most used database (inference, no usage figure).
- AWS RDS/Aurora is not asked about separately in the SO survey; AWS usage (41.8%) is only a proxy.

### Gaps
- No primary 2026 figures for Neon, PlanetScale, AWS RDS/Aurora, pgvector or Pinecone usage. No official DB-Engines vector DBMS ranking was retrievable.

## 6. Core skills: SQL and data modeling

### Takeaway
SQL remains a core skill: according to SO 2026, 73.3% of respondents used a database, and the top 5 systems by usage (PostgreSQL, SQLite, MySQL, SQL Server, MariaDB) are all relational/SQL.

### Cited Findings
- 73.3% (11,910) of SO 2026 respondents "used a database for storage, querying, deployment" — [SO 2026 Technology](https://survey.stackoverflow.co/2026/technology)
- Relational/SQL systems hold 5 of the top 6 usage places in SO 2026 (PostgreSQL 57.9%, SQLite 42.1%, MySQL 35.1%, SQL Server 27.1%, MariaDB 20.3%; Redis 28.3% is key-value) — [SO 2026 Technology data](https://survey.stackoverflow.co/2026/technology/data)

### Inferences
- Because relational databases dominate, SQL plus relational data modeling (normalization, indexes, transactions, migrations) is the most transferable database skill. Polyglot persistence (Redis/Valkey for caching, Elasticsearch for search, a vector extension for AI) builds on top of it.

### Gaps
- The SQL language percentage (SO "Programming languages" 2025/2026) was not retrieved in this research. It is in the language section of the SO survey: https://survey.stackoverflow.co/2026/technology
