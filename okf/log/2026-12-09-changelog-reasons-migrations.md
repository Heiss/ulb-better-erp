---
type: log-entry
date: 2026-12-09T07:30
kind: Decision
issues: []
---

Owner, 2026-12-09: an in-app changelog like the reference that explains
what changed **and why**; migrations must run stably with IDs as in the
reference. Recorded as CHG-01..07 ([Changelog with reasons](/architecture/changelog.md))
and MIG-01..08 ([Migrations](/ops/migrations.md)). Decided by Claude under
the owner's delegation [D]: the reason is the mandatory fragment field
`warum`; the view is core (no bundle, no switch); the migration ID is the
Laravel file stem, with the reference's append-only, after-release and
hotfix rules as `cargo xtask check-migrations`.
