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

In the merge queue this pull request then failed on a race between two
E2E spec files: `tickets.spec.ts` named the desk of the shared space
"IT-Service" while `tickets-routing.spec.ts` renamed it at the same time.
Both now take the name from `e2e/tests/desks.ts`; `desks.spec.ts` checks
that every spec writing a desk does.
