---
type: log-entry
date: 2026-12-09T09:30
kind: Code
issues: [176]
---

Migration guard (MIG-06, [Migrations](/ops/migrations.md)): `ulb
migrate:safe` migrates under a PostgreSQL advisory lock and refuses a
database with a recorded migration the binary does not know; every boot
refuses such a database too. Compose runs `migrate:safe`;
`cargo xtask compose-limits` refuses a service that runs `migrate`
directly; the E2E job runs two `migrate:safe` at once on a fresh database.
