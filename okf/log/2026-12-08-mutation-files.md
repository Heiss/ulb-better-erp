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
logic now has a real `mod` line. The floor ratchet no longer fails when a
floor below the default is removed (that makes the file stricter).
Coverage floors accept globs and per-crate files
(`crates/<crate>/coverage-floors.txt`), checked by the ratchet like the root
file, so a new command edits no shared floors file (#126).
