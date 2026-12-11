---
type: log-entry
date: 2026-12-11T09:30
kind: Code
issues: [287]
---

Work item IDs stay unique across GitLab projects (#287): `WI-<n>` was
already the platform's row id since #19; now proven. Two items with
issue `#20` in two projects are two badges, each resolving to its own
item; `!5` in two projects stays two merge requests, and a webhook of one
project (or of an unknown one naming `#20`) never reads or changes the
other's item. A source rule checks every artifact type: no `resolve`
looks badge numbers up in an `iid` column. Rule in
[gitlab-sync](/architecture/gitlab-sync.md).
