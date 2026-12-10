---
type: log-entry
date: 2026-12-10T10:30
kind: Decision and code
issues: [48, 50]
---

Second slice of bundle tickets (TKT-05): status by hand (five values),
deadline from the SLA (`set_sla_deadline`, for sla-workflows) or by hand
(the hand-set one wins), internal notes filtered for the requester on every
door, text blocks per space with four placeholders. Decided [V]: the
requester reads the status but not the deadline; no placeholder for the
writer's name (RCH-02); text blocks kept by `spaces.manage`. Page:
[tickets](/architecture/tickets.md).
Found by the phone keyboard walk: a `datetime-local` field takes one Tab
stop per segment; the deadline is a text field now, and the static rule
`segmentedFieldHits` (DS-A11Y-02, `design-rules.test.ts`) refuses every
segmented date or time field in the web client.
