---
type: log-entry
date: 2026-12-11T00:30
kind: Fix
issues: [304]
---

The nightly mutation run failed before the gate twice: cargo-mutants slices
its shards by default, so the slow mutants of the app crate filled shards
0 to 2, and one of them ran into the 120-minute job timeout (a fourth shard
lost its runner). `mutation.yml` now runs 24 shards with `--sharding
round-robin`, incremental builds and 180 minutes; `cargo xtask
mutation-gate --shard-timeout-minutes` fails a shard above 75 % of its
timeout while the run is still green. Two workflow tests keep both rules.
Page: [CI](/ops/ci.md).
