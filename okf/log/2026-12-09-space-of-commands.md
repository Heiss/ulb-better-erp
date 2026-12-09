---
type: log-entry
date: 2026-12-09T12:10
kind: Decision and code
issues: [205, 216]
---

Claude, under the owner's delegation (#205, security audit 2026-12-09):
every bundle command declares how its space is found, as
`CommandSpace { command, space: SpaceOf::Path | Object(hook) | Instance }`
registered next to it; `registry::execute` asks it before the switch
check. [D] a separate registration instead of a new field of `Command`:
a required field would break open pull requests 194, 202 and 210, which add
core commands, and the core has no switch to declare. The start check
refuses a bundle command without declaration, a core command with one,
`Instance` for a command with an object id (path parameter, `id` or
`*_id` field) and `Path` without `{space_id}`. Object hooks answer 404
for unknown or invisible objects before the switch, so the 403 reveals
nothing. Views have the same gap: #216.
