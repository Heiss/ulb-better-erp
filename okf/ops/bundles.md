---
type: Specification
title: Repository layout, core and feature bundles
description: The Laravel application at the root, the framework-free core, one Laravel package crate per feature bundle, and how this keeps merge conflicts low.
tags: [architecture, layout, bundles, merge-conflicts]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T17:30:00Z }
sources:
  - id: laravel-structure
    resource: https://laravel.com/rust/docs/structure
    title: Laravel for Rust - directory structure (read 2026-12-08)
  - id: laravel-packages
    resource: https://github.com/laravel/rust-framework/blob/eb0a7ab/docs/packages.md
    title: Laravel for Rust - package development
---

# Decisions

* **[E]** Small core and big feature bundles with dependencies between
  them (owner, project goal 2026-12-08).
* **[E]** Laravel for Rust is the framework for backend and web client,
  although it is beta (owner, 2026-12-08).
* **[V]** Layout:

| Path | Content |
|---|---|
| `/` (`Cargo.toml` package `ulb-better-erp`, lib `app`) | The Laravel application from the skeleton: `src/app.rs` configures it and registers the bundles' service providers, `database/`, `resources/` (Inertia, React, TypeScript), `tests/` |
| `crates/core` (`ulb-core`) | Framework-free core: the `Bundle` contract (key, dependencies) and `resolve`, the deterministic start order; fails on duplicate, invalid key, missing dependency, cycle. Information classes V1 to V4 (`InformationClass`, `Zone`, `Classified`, `Definition`) and the V4 flag (`FlagState`), see [zones](/architecture/zones.md) |
| `crates/bundles/<key>` (`ulb-bundle-<key>`) | One feature bundle = one Laravel package: a library crate with a `ServiceProvider` (config, routes, migrations, commands, views) and an implementation of `ulb_core::Bundle` |
| `crates/xtask` | Repository checks: `cargo xtask check-changes`, `check-classes`, `check-log`, `mutation-gate` |
| `e2e/` | Playwright tests against the running application |
| `tools/<name>/` | Planned **[V]**: TypeScript packages outside the Rust build, each with its own `package.json` and CI job |
| `okf/` | Decisions (this bundle) |
| `changes/` | Changelog fragments (German) |

* **[V]** Bundle rules:
  * A bundle depends on `laravel-rust` with `default-features = false`
    (packages guide) and on `ulb-core`; it uses another bundle only
    through that bundle's public API and only if it declares it in
    `Bundle::depends_on`.
  * The core holds only what at least two bundles need; a rule stays in its
    bundle until a second bundle needs it (as pattern 1 of the reference).
  * Every bundle outside the core gets an on/off switch **[V]**, via
    Laravel feature flags (`docs/feature-flags.md`); details open.
  * Key: 4 to 32 characters of `a-z`, `0-9`, `-` (enforced by
    `resolve`).

# Merge conflicts

* **[V]** The workspace lists `crates/bundles/*` by glob: a new bundle
  does not touch the workspace list.
* **[V]** Every bundle owns its migrations, routes, views and pages inside
  its crate, so two bundle PRs touch disjoint files.
* **[V]** Changelog fragments and log entries are one new file each.
* Remaining shared lines (conflict hotspots), one line per bundle, sorted
  by key so parallel additions land on different lines:
  * the dependency line in the root `Cargo.toml`;
  * `providers.add(...)` in `src/app.rs`;
  * `Cargo.lock` (regenerate, never hand-merge).

# Where Laravel for Rust and the bundle layout disagree

* **[U]** The framework documents one application crate; Cargo workspaces
  are not mentioned in its guides. The packages guide shows external crates
  added with `cargo add --path`, which is what a workspace member is.
  Verified only by building this scaffold, not by a bundle yet.
* Laravel discovers commands, listeners, jobs and config sections by
  attribute only in the `app` crate; a package registers them in its
  `ServiceProvider` (`config.discover(env!("CARGO_CRATE_NAME"), env)`).
* Providers run in the order added; Laravel does not know dependencies. The
  app therefore resolves the order with `ulb_core::resolve` and fails to
  start on a missing dependency **[V]**; not wired yet, it comes with the
  first bundle.
* Authentication guards can only be registered by the application, not by
  a package (packages guide): login stays in the application crate.
* Package migrations: registered by the provider (`migrations()`); how
  they order against the application's migrations is unverified **[U]**.
* Inertia pages of a bundle: the frontend build (`vite.config.ts`) is
  at the root; how a bundle ships its React pages is open **[U]**
  ("Building assets with Vite" in the packages guide is the starting
  point).
