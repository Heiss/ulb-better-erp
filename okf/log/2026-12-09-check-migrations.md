---
type: log-entry
date: 2026-12-09T08:15
kind: Code
issues: [173]
---

`cargo xtask check-migrations` (CI job "Fragments and OKF log") enforces
MIG-01 to MIG-04 of [Migrations](/ops/migrations.md), ported from the
reference's job "Migrations append-only": the ID form
`YYYY_MM_DD_HHMMSS_<name>` with a real date and time (the three skeleton
migrations are named exceptions); a migration of the base or of the last
release tag is never changed, renamed or removed; a migration that is new
against both sorts after the newest one of the last release; a pull
request into `hotfix/**` (or a push there) brings none. Without a release
tag the release rules are skipped with a notice.
