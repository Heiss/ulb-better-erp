---
type: log-entry
date: 2026-12-09T22:00
kind: Fix
issues: [234]
---

The nightly mutation run of 2026-12-09 failed in shards 3, 6 and 8 before
the gate: cargo-mutants exits with 3 when a mutant times out, and the
shards accepted only 2 (missed). Timeouts already count against the floors
in the gate. Every `cargo mutants` call now hands its exit code to
`cargo xtask mutants-exit` (passes 0, 2, 3; fails 1, 4 and anything else),
and a workflow test fails on a call that does not.

The same pull request was the first with a log entry since the directory
indexes are generated (#166): the append-only step of CI counted the
regenerated `okf/log/index.md` as a changed entry. The step now runs
`cargo xtask log-append-only`, which exempts the generated index and is
unit-tested.
