---
type: Policy
title: Demo data, maintenance and backup
description: Every bundle and core part brings a demo set loaded only by `ulb demo:seed`; the operator commands of the scratch image; how PostgreSQL is backed up, verified, restored and migrated.
tags: [ops, demo, seed, backup, restore, maintenance, cli, postgres]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-10T12:30:00Z }
sources:
  - id: owner-1133
    resource: project chat, 2026-12-10 11:33 UTC
    title: "Jedes Feature, jede Komponente bringt einen Demo-Datensatz mit ... nicht so, dass der Produktionsdocker das immer automatisch hat, sondern ... irgendeinen Befehl ... Wartungsaufgaben ... Backup-Konzepte ... Guck dir das bei Nova Imperium an ... Postgres"
  - id: nova
    resource: https://github.com/nova-imperium-game/nova-imperium (docs/operations.md, okf/log/2026-12-02-nova-commands-a.md, okf/log/2026-11-10-backup-before-migrations.md)
    title: Nova Imperium - operator commands `nova ...` in a scratch image, verified backup before every migration, fail-closed migrations
  - id: pg-backup
    resource: https://www.postgresql.org/docs/current/backup.html
    title: PostgreSQL - Backup and Restore (SQL dump, file system level, continuous archiving and PITR)
  - id: backup-guide
    resource: https://raw.githubusercontent.com/planetscale/database-skills/main/skills/postgres/references/backup-recovery.md
    title: Logical vs physical backups, PITR, verification, retention 7/4/12
  - id: pgbackrest-state
    resource: https://dev.to/jtorchia/pgbackrest-is-unmaintained-what-im-doing-with-my-postgres-backups-in-production-now-59ei
    title: pgBackRest without an active maintainer (2026); WAL-G plus a daily pg_dump as fallback
---

# Demo data

* **[E]** Every feature and every component brings a demo set, so a demo
  instance is filled; production never loads it on its own, only through
  an explicit command ([owner-1133]).
* **[D]** Contract: a `DemoSet` (`app::registry::demo`) registered with
  `inventory::submit!` next to the code it fills, like commands and
  permissions. Key: the bundle key, or `core-<part>` for a core part
  (`core-identity`, `core-org`, `core-roles`, `core-spaces`).
  `depends_on` names the sets whose records it uses; the order comes from
  `ulb_core::resolve`, the same rule as the bundles' start order.
* **[D]** Rules of a set: it runs again without harm (finds by a natural
  key, creates what is missing); invented names and `example.org`
  addresses only (GEN-01); no call to an outside system.
* **[D]** Command: `ulb demo:seed [--only a,b] [--password-file F]
  [--list]`. Refused unless `APP_ENV` is `local`, `testing` or `demo`
  (the same list as local accounts, because demo accounts sign in with a
  password), with no `--force` to get round it. Without `--password-file`
  the accounts it creates get a new random password, printed once; existing
  accounts keep theirs. `--only` adds the sets the named ones need.
* **[D]** Compose: the `seed` job of the demo profile runs `demo:seed`
  (it ran `db:seed --force` before); `docker compose logs seed` shows the
  password after the first `up`.
* **Checks** (`tests/demo.rs`, for all sets at once, so a new bundle cannot
  slip through):
  * every registered bundle has a demo set with its key; every set is a
    bundle or `core-<part>` and has a description;
  * `demo:seed` twice changes no row count of any table;
  * after `demo:seed` every table holds a row unless `demo-exempt.txt`
    names it with a reason; a named table must still be empty, so the file
    only shrinks (ratchet). A new table never goes into the file: its
    bundle or core part gets demo data instead.
  * unit tests: order, missing dependency, environments.

# Operator commands (scratch image)

* **[E]** The image is `FROM scratch` with the own CLI `/ulb`
  ([Docker](/ops/docker.md)); every maintenance task is a `ulb` command,
  as `nova <command>` in Nova Imperium ([nova]).
* Planned in the next pull request of this page **[V]**: `backup:create`,
  `backup:verify`, `backup:restore`, `backup:list`, and a backup before
  `migrate:safe` applies pending migrations. Section "Backup" below is the
  design; it becomes [D] with the code and its tests.

# Backup [V]

* **Why not `pg_dump` in the image:** `scratch` has no `pg_dump`, and a
  copied `pg_dump` must match the server's major version. Nova Imperium
  copies its SQLite file; PostgreSQL needs a consistent snapshot instead.
* **Logical backup in the binary:** one `REPEATABLE READ, READ ONLY`
  transaction (a consistent snapshot, as `pg_dump` takes it), `COPY ...
  TO STDOUT` per table of the application schema, written into one
  archive with a manifest: format version, application version, the
  applied migrations, per table its columns, row count and SHA-256.
  Files `0600`, newest N kept (`--keep`).
* **Restore:** only into an empty database, only by the version whose
  migrations match the manifest: it migrates the empty database, loads the
  tables in foreign-key order in one transaction, resets the sequences and
  compares the row counts. A newer version then upgrades with
  `migrate:safe`, the normal update path ([migrations](/ops/migrations.md)).
* **Verify:** `backup:verify` re-reads an archive (checksums, counts,
  migrations known to this binary); the CI restores a fresh backup into a
  second database and compares every table (restore test, not only a
  readable file: an untested backup does not count, [backup-guide]).
* **Before migrations:** as in Nova Imperium ([nova]), `migrate:safe`
  writes a verified backup first when migrations are pending and stops
  without migrating when it cannot.
* **Beyond one host [U], for the production HA layout:** continuous WAL
  archiving with point-in-time recovery (WAL-G, or Barman; pgBackRest has
  no active maintainer in 2026, [pgbackrest-state]) as a sidecar of the
  database, plus the logical backup above as the portable fallback.
  3-2-1: three copies, two media, one off site; retention 7 daily,
  4 weekly, 12 monthly ([backup-guide]). Secrets (`/run/ulb-secrets`) are
  backed up apart from the data.
