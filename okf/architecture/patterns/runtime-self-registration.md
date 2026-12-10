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
* The router (`registry::routes`, called once at the end of `web.rs`), the MCP
  endpoint and the start check iterate the registry, sorted by name, so
  the order is deterministic.
* No generated `mod` lists: modules declared in an `include!`-ed file are
  invisible to cargo-mutants (verified 2026-12-08). The central lists
  `src/lib.rs`, `crates/core/src/lib.rs`, `src/app.rs`,
  `src/routes/web.rs` and `src/routes/api.rs` keep real lines: a core
  slice adds at most its one `pub mod` line, a feature bundle's glue one
  line in the inline module `bundles` of `src/lib.rs`, declared a wave
  ahead, so the slice itself adds none
  ([repository layout](/ops/bundles.md), "First bundle").
* A test over the registry replaces the review of a list: parity of REST
  and MCP, every switch blocks its bundle, declarations valid at start.

# Limits

* `inventory` collects only what the binary links. Bundle glue is a module
  of the application crate, so it is always linked; a bundle crate holds
  no `inventory::submit!`.
* Order of registration is not defined by `inventory`; code must sort.
