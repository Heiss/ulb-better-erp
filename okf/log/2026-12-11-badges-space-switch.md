---
type: log-entry
date: 2026-12-11T04:30
kind: Fix
issues: [265]
---

Badges respect the space switch for every artifact type: `Badge` names
its artifact's space, and `references::resolve` drops a badge whose bundle
is off in that space, on REST, MCP and in links. Before, each bundle
resolver had to filter it and tickets forgot it at first (review of PR
261); its own filter is gone. Generic test over a fixture type:
`a_bundle_switched_off_in_a_space_resolves_no_badge_there_on_any_door`.
