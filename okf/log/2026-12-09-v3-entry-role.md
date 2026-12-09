---
type: log-entry
date: 2026-12-09T09:30
kind: Decision and code
issues: [158]
---

Decided by Claude under owner delegation: zone V3 admits by the root-only
permission key `zones.v3.enter` instead of the enrolment of the second
factor. Checked on every request in V3's own role assignments; the scope
of the assignment does not matter, the role must belong to the root. In
zone N only holders see the menu entry; staff without it no longer do.
Details and red-team: [zones](/architecture/zones.md).
