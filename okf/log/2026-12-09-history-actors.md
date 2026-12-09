---
type: log-entry
date: 2026-12-09T09:30
kind: Decision and code
issues: [163, 207, 208]
---

Decided by Claude under owner delegation: the event history names an
account as actor only to viewers who may see that person under RCH-02;
everyone else sees a hidden actor, without pseudonym. The rule moved into
the core (`Actor::sees_persons_of`, `sees_person`) and is shared with the
member list. `events.history` is now a `PERSON_VIEWS` entry of the RCH-02
test; `ATTRIBUTION_VIEWS` is gone. External names (#207) and person fields
in the values (#208) are follow-ups. Details: `okf/architecture/roles.md`.
