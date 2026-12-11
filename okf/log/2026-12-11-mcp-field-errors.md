---
type: log-entry
date: 2026-12-11T15:45
kind: Fix
issues: [17]
---

Follow-up of the gitlab-sync closing package (#17). Finding: MCP dropped
the field errors of a `422` that REST answers; `structuredContent` now
carries `errors` as REST does. The generic
`every_write_command_refuses_alike_on_both_doors` keeps every write
command of every bundle in line on both doors, and
`tests/gitlab_sync_doors.rs` compares every gitlab-sync command, writes
included, on both doors and fails for a new command without a case.
Pages: [registry](/architecture/registry.md),
[gitlab-sync](/architecture/gitlab-sync.md) (G16).
