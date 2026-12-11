---
type: log-entry
date: 2026-12-11T00:30
kind: Code
issues: []
---

PR 266 had auto-merge on and a green CI Gate for nine hours but GitHub never
put it into the merge queue. New scheduled workflow `stuck-merges.yml` with
`cargo xtask stuck-merges`: every 30 minutes, ready pull requests outside the
queue turn the run red and fill one issue. Page:
[stuck merges](/ops/stuck-merges.md).
