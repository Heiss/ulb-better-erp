---
type: Architecture
title: Runtime self-registration
description: Commands, views and bundles register themselves with inventory::submit! in their own file; the router and the MCP endpoint iterate the registry, no shared list names them.
tags: [architecture, patterns, merge-conflicts, registry]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T19:45:00Z }
---

# Problem

`src/routes/web.rs` held one line per slice and conflicted in 3 of 21 pull
request pairs (issue 125, measured 2026-12-08 18:55 UTC). The same would
happen to a list of MCP tools and of switches.

# Pattern [D]

* A command, a group of views or a bundle is a `static` value submitted
  with `inventory::submit!` next to its implementation
  ([Registry](/architecture/registry.md)). `inventory` is already a
  dependency of Laravel for Rust.
<<<<<<< HEAD
* The router (`registry::routes`, called once from `web.rs`), the MCP
  endpoint and the start check iterate the registry, sorted by name, so
  the order is deterministic.
* Compile-time module lists (`pub mod x;`, the provider list) stay with
  [registration by directory](/architecture/patterns/registration-by-directory.md)
  (build script); both patterns together leave no hand-edited list.
=======
* The router (`registry::routes`, called once at the end of `web.rs`), the MCP
  endpoint and the start check iterate the registry, sorted by name, so
  the order is deterministic.
* No generated `mod` lists: modules declared in an `include!`-ed file are
  invisible to cargo-mutants (verified 2026-12-08). The central lists
  `src/lib.rs`, `crates/core/src/lib.rs`, `src/app.rs`,
  `src/routes/web.rs` and `src/routes/api.rs` keep real lines: a core
  slice adds at most its one `pub mod` line, a feature adds none (it is a
  bundle crate under `crates/bundles/` and registers itself). The
  provider list for bundle crates is generated from `crates/bundles/*`
  once the first bundle exists
  ([registration by directory](/architecture/patterns/registration-by-directory.md)).
>>>>>>> origin/main
* A test over the registry replaces the review of a list: parity of REST
  and MCP, every switch blocks its bundle, declarations valid at start.

# Limits

* `inventory` collects only what the binary links. An unreferenced bundle
  crate registers nothing; the generated provider list references every
  bundle crate.
* Order of registration is not defined by `inventory`; code must sort.
