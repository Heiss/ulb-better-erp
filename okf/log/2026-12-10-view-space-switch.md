---
type: log-entry
date: 2026-12-10T01:50
kind: Decision and code
issues: [216]
---

The per-space bundle switch now also holds for views that address an
object by its own id (`/tickets/{ticket}`), closing red-team R14 and core
risk C16. [V] by Claude, modelled on `CommandSpace` (#205): `Views` gets
`params`, one `ViewParam { name, space }` per route parameter other than
`{space_id}`, with `SpaceOf::Object(hook)` or `SpaceOf::Instance`. The
views middleware `require_bundle` asks the hook with the signed-in caller,
sends a guest to sign in first, and answers `500` for an undeclared
parameter. A generic test walks every view route of every bundle; the
start check refuses declarations on core views, `space_id` or `Path` as a
parameter, and duplicates. Page: [registry](/architecture/registry.md).
