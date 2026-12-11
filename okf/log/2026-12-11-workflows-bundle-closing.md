---
type: log-entry
date: 2026-12-11T15:00
kind: Feature
issues: [37]
---

Workflows bundle closing package (#37): sub-issues #38 and #39 closed;
switch tested (`the_switch_of_a_space_stops_its_documents`, registry-wide
switch test); new `tests/workflow_doors.rs` runs every command, writes
included, through REST and MCP and fails when a command is missing from
its list. Finding from #39 fixed: a reader of a document (a ticket's
requester) could run the team's transitions; now `Facts::reader_only`
offers and runs none. Abuse rows W12, W13. Page:
[workflows](/architecture/workflows.md).

Second finding (E2E of this PR, also red once on main): forms cleared
their field after an awaited send, wiping text typed meanwhile (a ticket
note typed while the answer was sending was lost). Fixed with
`ui/sent.ts` `afterSend` on the ticket page, the chat composer and the
workflow comment; `ui/sent.test.ts` fails any `.tsx` that clears a field
with a literal `''` after `await`/`.then(`.
