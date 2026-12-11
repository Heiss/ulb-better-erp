---
type: log-entry
date: 2026-12-10T17:50
kind: Fix
issues: [279, 239]
---

`cargo xtask shared-files` failed #239 for replacing one planned row of
`okf/design/checks.md` with the real one. A shared list makes pull
requests conflict by growing; a replaced line or a split list does not.
The check now fails only an edit that adds more lines than it deletes
(`git diff --numstat`); a unit test covers growth, shrink and binary files.
