---
type: log-entry
date: 2026-12-10T13:00
kind: Feature
issues: [19]
---

Bundle `gitlab-sync`, slice #19: work items `WI-<n>` stored as GitLab
issues and synced both ways. The platform creates and changes them through
the outbox (`gitlab.issue.create`, `gitlab.issue.update`); a marker in the
description makes a repeated delivery find its issue. A pull every minute
(and `gitlab_sync.sync`) takes issues created or changed in GitLab into
the read model and the event log with GitLab's time. [D] by Claude:
polling instead of webhooks. [V]: the type `WI` lives in `gitlab-sync`
until the bundle `work-items` (#21) takes it over. Page:
[gitlab-sync](/architecture/gitlab-sync.md).
