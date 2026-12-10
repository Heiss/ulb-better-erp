---
type: log-entry
date: 2026-12-10T03:00
kind: Decision and code
issues: [152]
---

The outbox's operator view is reachable over REST and MCP:
`core.outbox.failed` and `core.outbox.retry`, the same behaviour as the
console commands, guarded by the new root-only key `core.outbox.manage`.
[V] by Claude: the list leaves the payload out (it may name the person a
mail goes to); retry answers `404` for an unknown entry and `422` for one
that is not failed. Page: [outbox](/architecture/outbox.md).
