---
type: log-entry
date: 2026-12-11T04:40
kind: Fix
issues: [304]
---

The first run of the balanced mutation setup (24 round-robin shards,
started by hand on main) finished every shard within 50 to 102 minutes,
but one shard lost its hosted runner after 101 minutes and the run failed
before the gate. New workflow `mutation-rerun.yml`: after a red run of
`mutation.yml` on `main`, it re-runs the failed jobs once when every failed
job carries GitHub's annotation for a lost runner (`cargo xtask
runner-lost`). Page: [CI](/ops/ci.md).
