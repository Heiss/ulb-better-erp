---
type: Architecture
title: Central lists stay alone
description: A pull request that changes a crate root's mod list or a route file changes nothing else; new modules are declared first as stubs in a pull request of their own.
tags: [architecture, patterns, merge-conflicts, ci]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T20:40:00Z }
---

# Problem

Every core slice appended `pub mod <part>;` to `crates/core/src/lib.rs`.
Measured 2026-12-08 ([merge conflicts](/ops/merge-conflicts.md)): the file
conflicted in 4 of 21 pairs; later PR #137 conflicted with #113 at the
last line under the comment "pub mod lines below it", and with #135
because rustfmt sorts the block and both inserted right after
`pub mod org;`. Position tricks cannot help: two insertions next to the
same line always conflict.

A generated `mod` list (build.rs + `include!`) is not a way out: its
modules are invisible to cargo-mutants
([registration by directory](/architecture/patterns/registration-by-directory.md)).

# Pattern [D]

* The central lists are named in `central-lists.txt`: the `mod`/`pub use`
  lists of `crates/core/src/lib.rs` and `src/lib.rs`, and the route files
  that hold one `registry::routes` call (#129). `src/app.rs` joins when its
  provider list is generated.
* **A pull request that changes a central list changes nothing else** but
  other central lists, new stub files (comments only) and documentation
  (`okf/`, `changes/`, Markdown). So a new module is declared once, in a
  "declare" pull request with `pub mod <part>;` and an empty
  `<part>.rs` that names its issue; it has no code, its CI is short, it
  merges in minutes. The slice then edits only its own files and never
  conflicts with another slice in the list.
* Several declare pull requests at the same time can still conflict with
  each other, but they are tiny and serial through the merge queue; the
  coordinator declares all known parts of a wave in one declare pull
  request (core table of [bundles](/architecture/bundles.md)).
* New parts are not re-exported at the crate root (`pub use`); callers use
  `ulb_core::<part>::Type`, so the slice does not need the list either.
* Check: `cargo xtask central-lists <pr> <name-status>` in the CI job
  "Fragments and OKF log", pull requests only. Pull requests opened before
  the rule (number below `since` in `central-lists.txt`) are not checked.
