---
type: log-entry
date: 2026-12-11T00:40
kind: Decision and code
issues: [208]
---

RCH-02 now also holds for person fields in `before`/`after` of
`events.history`. [V] by Claude: a type declares them with
`persons::PersonFields { prefix, fields, not_persons }`; the history
replaces every account or external name the viewer may not see by
`"hidden"`, under the actor rules of #163 and #207. `append` refuses an
undeclared field whose name says it holds a person and a person field
with any other value than IDs, names, null or a list of those, so a
bundle cannot forget the declaration. Page:
[roles](/architecture/roles.md).
