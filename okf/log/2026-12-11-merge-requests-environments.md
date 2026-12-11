---
type: log-entry
date: 2026-12-11T09:00
kind: Feature
issues: [20]
---

Merge requests, pipelines and environments of a work item (#20): GET
`/api/work-items/{item_id}/delivery` (command
`gitlab_sync.items.delivery`, REST and MCP) lists the merge requests
GitLab relates to the item's issue with their latest pipeline and review
app, and every environment of the project. Copies in
`gitlab_merge_requests`, `gitlab_environments`, `gitlab_refreshes`;
refreshed by GitLab's webhook `POST /webhooks/gitlab` (secret from
`GITLAB_WEBHOOK_TOKEN_FILE`, queued job) and a polling fallback every
minute (10 items, 2 projects, tried longest ago first; a refused read
counts as tried so it cannot starve the others, a finding of the review). New generic webhook entry
`src/http/webhooks.rs`: bundles register a path, one global middleware
caps size and rate. Design and abuse rows G13-G15 in
[gitlab-sync](/architecture/gitlab-sync.md).
