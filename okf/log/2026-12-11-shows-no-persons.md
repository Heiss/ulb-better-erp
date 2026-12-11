---
type: log-entry
date: 2026-12-11T04:30
kind: Code
issues: [281]
---

A read command that shows no persons declares it next to itself
(`registry::ShowsNoPersons`, `inventory::submit!`) instead of a line in
`WITHOUT_PERSONS` of `tests/roles.rs`, the list 7 of 40 merges edited
(#279). The old list is closed; `core.changelog.list` moved as the first
example. Tests: an undeclared read command and a declaration for an
unknown command both fail. The reference prefix test already checks rules
on main (since the tickets bundle), so it stays as it is.
