---
type: log-entry
date: 2026-12-09T08:30
kind: Code
issues: [175, 176]
---

Declared `changelog` (#175) and `migrations` (#176) in `src/lib.rs` as
stubs, so their slices never edit the mod list
([central lists](/architecture/patterns/central-lists.md)). No changelog
fragment: nothing users notice.
