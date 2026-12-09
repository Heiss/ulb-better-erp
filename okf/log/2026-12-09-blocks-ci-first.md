---
type: log-entry
date: 2026-12-09T00:45
kind: Decision and code
issues: []
---

Claude, under the owner's delegation: while an open pull request labelled
`blocks-ci` exists, the merge queue fails every other entry in its first
job, so the fix for a red main goes first (okf/ops/ci.md, "A red main goes
first"). Cause: the serde 1.0.229 fix waited behind every queue entry.
