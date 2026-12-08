---
type: log-entry
date: 2026-12-08T19:50
kind: Decision and code
issues: []
---

Found: modules declared in a build.rs-generated, include!-ed file are
invisible to cargo-mutants; the logic of `cargo xtask conflicts` was never
mutated. New check `cargo xtask mutation-files` in the CI fails on any Rust
file cargo-mutants does not see and no exclude glob names. The conflicts
logic (`commands/conflicts/`) now has a real `mod` line in `main.rs`; the
generated list holds only the single-file wrappers.
