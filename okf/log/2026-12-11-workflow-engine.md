---
type: log-entry
date: 2026-12-11T08:00
kind: Feature
issues: [38]
---

New bundle `workflows` (WF-01): versioned workflow definitions (states,
transitions, conditions, validators, post-functions), one workflow per
artifact type, documents whose transitions the server checks on page,
REST and MCP, and post-function hooks other bundles register. Found on the
way: serde ignores extra fields of unit variants in a tagged enum, so a
definition with a typo in a post-function was accepted; every variant is
now a struct variant, checked generically for each one. The browser
tests found a second class: check-then-insert writes (bind, create, next
version) answered `500` when two managers wrote at once; each is one
`ON CONFLICT` statement now, and the server tests force the race with a
second database session. Page:
[workflows](/architecture/workflows.md).
