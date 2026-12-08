---
type: log-entry
date: 2026-12-08T19:50
kind: Code
issues: []
---

`cargo xtask conflicts` counts a conflicted file only when both pull
requests edit it in their own diff. Before, a pull request that had merged a
newer `main` failed against an older one that had not
(okf/ops/merge-conflicts.md).
