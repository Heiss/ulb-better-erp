---
type: Architecture
title: Rust stack
description: Proposed libraries and tools for the Rust implementation, each mapped to the requirement or the reference-project practice it serves.
tags: [architecture, rust, laravel-rust, postgres, mcp, sandbox]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:00:00Z }
sources:
  - id: laravel
    resource: https://laravel.com/rust/docs/installation
    title: Laravel for Rust, installation (beta, docs 0.x), read 2026-12-08
  - id: rmcp
    resource: https://docs.rs/crate/rmcp/3.12.1
    title: rmcp, the official Rust MCP SDK
  - id: mutants
    resource: https://docs.rs/crate/cargo-mutants/latest/source/README.md
    title: cargo-mutants 26.2.0
  - id: codeql
    resource: https://github.blog/changelog/2025-10-14-codeql-scanning-rust-and-c-c-without-builds-is-now-generally-available
    title: CodeQL Rust generally available (2025-10-14)
  - id: stalwart
    resource: https://alternativeto.net/news/2026/11/open-source-mail-server-stalwart-v1-2-begins-as-drop-in-replacement-for-microsoft-exchange/
    title: Stalwart 1.2, Exchange protocols (2026-11)
---

All entries are **[V]** unless marked. Versions were checked on 2026-12-08.

# Server

| Concern | Choice | Why |
|---|---|---|
| Framework | Laravel for Rust, beta, docs 0.x [^laravel] [E owner 2026-12-08] | Routing, middleware, sessions, DB, queues, mail, notifications, broadcasting, testing helpers; built on Axum and Tokio; Rust 1.99+; CLI `laravel` |
| Database | PostgreSQL (crate feature `database-postgres`, the framework default) | Thousands of concurrent users (C3); SQLite feature only for dev mode; pending Q2 |
| Realtime | the framework's broadcasting [U: transport not documented on the installation page]; else SSE with PostgreSQL `LISTEN/NOTIFY` | Chat (CHT-01), board updates; stateless app instances scale out |
| Jobs | the framework's queue (database table) | Outbox, mail intake, GitLab webhook processing |
| GitLab | REST + GraphQL client, webhooks into a read model | GRD-01 with TKT-04 speed (C2) |
| Mail | the framework's mail for SMTP out [U: driver]; IMAP in (`async-imap`); Stalwart container in test env [^stalwart] | C4 reading 1 |
| JS sandbox | `deno_core` (V8) per run in an isolated worker process/container, tools as ops only | AUT-06 JavaScript [E], AUT-07 isolation [E]; the prototype assumed a Deno-like runtime |
| MCP | `rmcp` 3.x [^rmcp], streamable HTTP, rights of the calling person | GRD-14 [E] |
| Config | fails hard on an invalid value, `NAME` and `NAME_FILE` exclusive | As nova-imperium [E there] |

# Web client

* **[E]** Laravel for Rust (owner, 2026-12-08). New apps come with
  Inertia, React, TypeScript, Tailwind and Vite Plus [^laravel].
* **[V]** Keep that default: pages are Inertia page components per bundle
  (`crates/bundles/<name>/resources/js/`), the board (BRD-01) and the flow
  map (FLV-04) are React components. Node.js LTS is a build dependency.
* **[V]** Client logic is tested with Vitest and mutated with Stryker, as
  in nova-imperium; server logic with cargo-mutants.
* **[U]** Whether a bundle crate can ship its own Inertia pages and
  migrations, or the framework expects one `resources/` tree per app, is
  not documented on the installation page. If not, the app crate holds
  `resources/js/pages/<bundle>/` folders and a generated page index.

# Tests and checks

| Practice in nova-imperium | Rust equivalent |
|---|---|
| Vitest | `cargo nextest`, `proptest` (fixed seed), `insta` snapshots |
| Stryker, per-file floors | `cargo-mutants` 26.2 [^mutants] with `--in-diff` for PRs, sharded nightly; floors file per source file |
| Coverage 90/85 | `cargo-llvm-cov` |
| ESLint complexity ≤ 10, function ≤ 50 lines | `clippy` `cognitive_complexity`, `too_many_lines` set in `clippy.toml`, `-D warnings` |
| dependency-cruiser | Cargo crate boundaries + a check of the allowed dependency list |
| knip, jscpd | `cargo-udeps` / `cargo-machete`; jscpd also reads Rust |
| pnpm audit | `cargo-deny` (advisories, licences, bans) |
| CodeQL | CodeQL Rust, GA since 2025-10 [^codeql] |
| gitleaks, Trivy | unchanged |
| SQL placeholders gate | sqlx/SeaORM bind parameters; a lint that forbids `format!` into SQL [V] |
| Playwright + axe | unchanged, TypeScript (no maintained Rust binding [U]) |
| - | Load: `goose` (Rust) scenarios, nightly and on demand (S10) |

# AI driver package

* **[V]** `tools/ai-driver` (TypeScript): starts the app with seed data,
  exposes an MCP server with high-level steps (sign in as role, open
  artifact, act, read screen state) on top of Playwright, and records
  traces. Agents use it to try the app and file findings (S10).
* **[V]** It uses only the public UI and the product MCP; no test hooks in
  the server, as in nova-imperium ("Der Server bekommt keinen Testcode").

[^laravel]: laravel.com/rust/docs/installation, read 2026-12-08.
[^rmcp]: rmcp 3.12.1, docs.rs.
[^mutants]: cargo-mutants 26.2.0 README.
[^codeql]: GitHub changelog 2025-10-14.
[^stalwart]: alternativeto.net news, 2026-11-27.
