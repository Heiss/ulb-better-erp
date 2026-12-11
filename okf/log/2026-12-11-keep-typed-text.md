---
type: log-entry
date: 2026-12-11T14:00
kind: Fix
issues: [50]
---

The ticket handling E2E failed once: the answer field emptied itself when
its slow send returned, after the user had already typed a note into it, so
the required field blocked the note's save. The same happened in the chat
and on workflow documents. A successful send now empties a field only while
it still holds the sent text (`clearSent`, DS-FRM-05); a design rule forbids
`set…('')` in components. Page: [patterns](/design/patterns.md).
