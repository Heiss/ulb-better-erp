---
type: log-entry
date: 2026-12-10T08:50
kind: Fix
issues: [259]
---

The generated `okf/log/index.md` no longer lists one line per entry
(#259). Entries are named by date, so every open pull request with a log
entry added a line next to the others and the CI job "Merge conflicts"
paired them all: #258 conflicted with #254 to #257 in this file alone,
#252 with #250. The index is now a fixed text; `cargo xtask okf-index`
still reads every entry's front matter, and a unit test proves a new
entry leaves the index unchanged.
