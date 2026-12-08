---
type: log-entry
date: 2026-12-08T21:30
kind: Code
issues: [14]
---

Declared the application part `outbox` (#14) as a stub in `src/lib.rs`
ahead of its slice: the outbox table, its jobs and operator commands need
the framework, so they live in `src/outbox/` next to the framework-free
rules in `crates/core/src/outbox.rs`
(okf/architecture/patterns/central-lists.md).

The declare pull request carries the label `kein-changelog`: it changes
`src/` but nothing a user can notice.
