---
type: log-entry
date: 2026-12-11T13:30
kind: Feature
issues: [39]
---

Workflows: feedback to requesters (#39, TKT-06). New post-function
`feedback` (one per transition, placeholders `{{artifact}}`, `{{state}}`,
`{{transition}}`, checked when stored); the bundle of the artifact type
delivers it through a `FeedbackSink`. Tickets turn it into the team's
answer and a mail via mail-gateway (optional). `mail_gateway::notify` is
the shared helper for optional notification mails (also used by chat
mentions). Tests: `tests/workflow_feedback.rs`, crate definition and
engine tests. Page: [workflows](/architecture/workflows.md).
