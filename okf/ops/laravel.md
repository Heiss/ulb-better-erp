---
type: Reference
title: Laravel for Rust
description: Framework version, commands, conventions from the skeleton, the agent skills it ships, and the risks of a beta framework.
tags: [laravel, framework, rust, frontend]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:30:00Z }
sources:
  - id: install
    resource: https://laravel.com/rust/docs/installation
    title: Laravel for Rust - installation (read 2026-12-08)
  - id: skeleton
    resource: https://github.com/laravel/rust/tree/v0.2.0
    title: Laravel for Rust application skeleton
  - id: framework
    resource: https://github.com/laravel/rust-framework/tree/eb0a7ab
    title: laravel-rust framework source and docs
---

# Facts (from the sources, 2026-12-08)

* Crate `laravel-rust` 0.2.0 (crates.io, updated 2026-12-04), imported as
  `laravel`; built on Axum and Tokio; MIT.
* Needs Rust 1.99 or later (pinned in `rust-toolchain.toml`), Node.js LTS,
  Git. Database PostgreSQL by default; SQLite and MySQL are features.
* Frontend: Inertia v3, React, TypeScript, Tailwind, Vite Plus.
* Tests: `cargo test` (or `cargo nextest run`); `#[laravel::test]`
  gives each test an isolated application and its own numbered copy of the
  test database inside a never-committed transaction, so tests run in
  parallel. Time: `laravel::now()`, in tests `app.travel(..)`,
  `freeze_time()`; never `SystemTime::now()`.

# Decisions

* **[E]** Use Laravel for Rust for backend and web client, although beta
  (owner, 2026-12-08).
* **[V]** The repository was created from the skeleton (not with the
  `laravel` CLI installer, which is a piped shell script); see
  `THIRD_PARTY_NOTICES.md`.
* **[V]** The skeleton's agent guidance is kept: conventions below, skills
  in `.agents/skills/`. Read the version-matched framework docs before
  using an API; never guess it from Laravel PHP or other Rust frameworks
  (skill `writing-laravel-rust-apps`).

# Conventions (from the skeleton's AGENTS.md)

* Handlers lean and resource-oriented (`index`, `show`, `create`,
  `store`, `edit`, `update`, `destroy`); a non-CRUD operation gets
  its own sub-resource handler module.
* Organise by domain; a model's factory and policy live in the model's file.
* Clear domain names, short functions, shallow structure; no speculative
  repositories or wrappers. Comments only for a non-obvious why.
* HTTP feature tests (`app.get`, `app.post`) with subsystem fakes
  (`queue::fake`, `mail::fake`); jobs, listeners and scheduled code
  tested directly. Do not test framework behaviour.

# Commands

| Task | Command |
|---|---|
| Run app, queue worker and Vite | `laravel dev` or `npm run dev` (http://127.0.0.1:8000) |
| App commands | `laravel <command>` or `cargo run -- <command>` (`migrate`, `route:list`, `list`) |
| Rust tests | `cargo test --workspace` |
| Frontend | `npm run types:check`, `npm run check`, `npm run build` |

# Risks

* **[V]** 0.x: breaking changes before 1.0 are possible. Every
  `laravel-rust` update waits for the owner in Renovate's Dependency
  Dashboard and is applied with the skill `upgrading-laravel-rust`
  (`docs/upgrade.md` of the installed version).
* **[U]** Load for thousands of concurrent users is not measured; the load
  test belongs to the testing strategy (`okf/ops/testing.md`).
