---
type: log-entry
date: 2026-12-08T23:40
kind: Code
issues: [149]
---

GDPR redaction in the event log: one `SECURITY DEFINER` function, executable
only by the role `ulb_maintenance`, replaces named values with "[gelöscht]"
and logs itself as an event `redacted`; console command `events:redact`.
See [Event log](/architecture/event-log.md).
