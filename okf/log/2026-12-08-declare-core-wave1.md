---
type: log-entry
date: 2026-12-08T20:50
kind: Code
issues: [12, 14]
---

Declared the core parts `events` (#12) and `outbox` (#14) as stubs in
`crates/core/src/lib.rs` ahead of their slices, so the slices do not edit
the mod list (okf/architecture/patterns/central-lists.md).
