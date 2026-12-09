---
type: log-entry
date: 2026-12-08T22:50
kind: Code
issues: []
---

The night-culprit search keeps its decisions in `culprit/steps.rs` behind a
`Host` trait, tested with a fake host; `culprit/shell.rs` is a thin wrapper
and needs no 0 line in `coverage-floors.txt`. The thin-wrapper check no
longer reads `impl Trait for Type` as a loop.
