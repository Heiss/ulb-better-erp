---
type: log-entry
date: 2026-12-08T21:25
kind: Code
issues: []
---

CI: on a pull request the base of every diff is the first parent of
GitHub's merge commit, not the event's `base.sha`. When main moved between
a push and the checkout, the old base made `cargo xtask central-lists`
blame PR 144 for the files of PR 139 (run 48163176147). Job "Detect
changes" in `.github/workflows/ci.yml`; see [CI](/ops/ci.md).
