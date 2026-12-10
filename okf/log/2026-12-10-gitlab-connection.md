---
type: log-entry
date: 2026-12-10T07:00
kind: Feature
issues: [18]
---

First feature bundle `gitlab-sync`, slice #18: settings `GITLAB_URL`,
`GITLAB_TOKEN_FILE`, `GITLAB_ROOT_GROUP`; the operator's health check
(command `gitlab_sync.health`, console `gitlab:health`); GitLab groups as
department -> teams -> projects and their links to organisation units
(`gitlab_group_links`). [D] by Claude: a wrong setting does not stop the
start but shows as `misconfigured`; deeper subgroups belong to their team.
Contract tests replay recorded GitLab answers, also over HTTP. Found on
the way and fixed with a test: the registry ran an object hook before the
instance switch (`an_instance_switch_refuses_before_the_hook`), and the
generic switch test left path parameters other than `note` empty. Page:
[gitlab-sync](/architecture/gitlab-sync.md).
