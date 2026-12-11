---
type: log-entry
date: 2026-12-10T13:30
kind: Decision and code
issues: []
---

Backups without `pg_dump` (scratch image): `ulb backup:create`, `backup:verify`,
`backup:list`, `backup:restore` and `migrate:safe --backup-dir`, which Compose
runs into the new volume `backups` before pending migrations, as Nova
Imperium does. Snapshot in `REPEATABLE READ`, `COPY` per table, manifest
with migrations and SHA-256; restore only into an empty database of the
same migrations. `tests/backup.rs` restores the demo data of every bundle
and compares every table; the CI job "Migrations" runs the round trip with
the real binary. Page: [demo, maintenance and backup](/ops/demo-and-maintenance.md).
