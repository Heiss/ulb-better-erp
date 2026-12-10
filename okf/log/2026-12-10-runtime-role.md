---
type: log-entry
date: 2026-12-10T03:20
kind: Decision and code
issues: [147]
---

The application no longer connects as the owner of its tables. [V] by
Claude: the migrating account owns everything and creates the runtime
login `ulb_app` (member of `ulb_runtime` only) after the migrations;
`ulb_runtime` reads and writes every table but holds only `SELECT` and
`INSERT` on `artifact_events` and `SELECT` on `migrations`. Compose runs
the server and the worker as `ulb_app` in both zones. Checks: generic
test over every table's rights, forbidden statements as the role, and a
SQL check as the real login in the Compose smoke. Page:
[database roles](/ops/database-roles.md).
