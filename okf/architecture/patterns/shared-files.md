---
type: Architecture
title: No new shared lists
description: A pull request fails when it edits a file that more than 5 of the last 40 merges edited, unless shared-files.txt lists it with a reason; the fix is a pattern that splits the list.
tags: [architecture, patterns, merge-conflicts, ci]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-10T12:40:00Z }
---

# Problem

On 2026-12-10, 26 of 66 pairs of open pull requests conflicted. Almost all
conflicts were in lists every feature appends to: the log index (16 pairs),
the dependency lines of bundle crates in `Cargo.toml`, the page lists of
the OKF indexes, the exact list of reference prefixes in
`tests/references.rs`, `WITHOUT_PERSONS` in `tests/roles.rs` (#279). The CI
job "Merge conflicts" sees such a file only once two open pull requests
collide in it, and then fails the newer one, which did nothing wrong.

# Rule

**[D]** (Claude under the owner's standing rule of 2026-12-10: every finding
becomes a check as generic as possible, so the same fault cannot recur)

* `cargo xtask shared-files` counts, for every file the pull request edits
  (status `M`; added, deleted and renamed files do not count), how many of
  the last `window` (40) first-parent merges on `main` edited it. More than
  `limit` (5) fails the pull request when it also grows the file (more
  lines added than deleted, `git diff --numstat`), unless
  `shared-files.txt` lists the file (`shared <path>`, a trailing `/`
  covers a directory) with a reason. A shared list grows; an edit that
  replaces a line, and the pull request that splits a list, do not (found
  2026-12-10: #239 replaced one planned row of `okf/design/checks.md`).
* A new `shared` line needs the owner (label `owner-review`); the check
  compares with the base's `shared-files.txt`.
* The check notes listed files that fewer than `limit` merges edit now, so
  a line whose pattern landed can go.
* Runs in the CI job "Fragments and OKF log" on pull requests.

# The fix for a shared list

Split it so a feature adds its own file instead of a line:

* one file per entry (changelog fragments, log entries, migrations),
* self-registration next to the code (`inventory::submit!`, registration
  by directory),
* generated lists that name no entry (OKF indexes, [OKF index](/ops/okf-index.md)),
* checks of rules instead of exact lists in tests (sorted, unique,
  required members present),
* a declare pull request for lists that must name each member
  ([central lists](/architecture/patterns/central-lists.md)).

# Tests

`crates/xtask/src/shared_files_tests.rs`: parsing of config and history,
the window, the limit, listed files and directories, new lines, unneeded
lines.
