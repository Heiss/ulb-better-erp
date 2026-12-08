---
type: Architecture
title: Registration by directory
description: A new command, provider or page is a new file in a directory that a build script lists; no shared list is edited by hand.
tags: [architecture, patterns, merge-conflicts]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T19:00:00Z }
---

# Problem

A shared list that every feature extends by hand (a `match` of commands, a
provider list, a page index) makes every pair of feature pull requests
conflict at the same lines. First measured 2026-12-08 by
[merge-conflicts](/ops/merge-conflicts.md): 3 of 3 open pull requests
conflicted in `crates/xtask/src/main.rs`, each adding one line to the
command `match`, the `mod` list and the usage text.

# Pattern [D]

* Each entry is one thin wrapper file in a directory that holds only such
  entries (`crates/xtask/src/commands/<name>.rs`).
* Each module exports the same small interface (here `USAGE` and
  `run(&[String])`).
* A build script lists the directory, sorted, and generates the `mod`
  declarations and the registry (`OUT_DIR/commands.rs`); the name comes from
  the file name (`_` becomes `-`), so it cannot differ from the file.
* The shared file (`main.rs`) only dispatches over the generated registry and
  never names an entry. A test checks the registry is sorted and unique.
* **Limit (found 2026-12-08):** cargo-mutants does not expand `include!`,
  so modules declared in the generated file are invisible to it and their
  code is never mutated. Therefore the generated list holds only the
  wrappers, which read files and call a tested module; the logic is a module
  with a real `mod` line in `main.rs` (sorted, one line per command with
  logic), process and network glue in a file named `shell.rs`. One glob each
  in `.cargo/mutants.toml` excludes the wrappers and every `shell.rs`.
  `cargo xtask mutation-files` (CI job "Rust lint and tests") fails on any
  Rust file that cargo-mutants does not see and no glob excludes, so a
  generated `mod` list for code with logic cannot slip in again. Coverage floors take globs too and live per crate
  (`crates/xtask/coverage-floors.txt`: `crates/xtask/src/commands/*.rs 0`),
  so a new wrapper edits no shared floors file (#126).

# Where it applies next

* `cargo xtask` commands: built (this page's first use).
* The application's provider list in `src/app.rs` and the client's page
  index: the same mechanism over `crates/bundles/*`
  ([patterns](/architecture/patterns.md) item 2), glue only. Module lists
  with logic (`src/lib.rs`, `crates/core/src/lib.rs`) keep real `mod`
  lines; features register at runtime (registry thread, PR #129).
