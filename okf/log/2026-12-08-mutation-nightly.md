---
type: log-entry
date: 2026-12-08T18:45
kind: Decision
issues: []
---

The owner kept the nightly complete mutation run on main as the safety net
(18:28 UTC): errors surface before the release pull request, and nights are
idle. Pull requests, the merge queue and pushes to main still run no mutation
tests (okf/ops/ci.md).
