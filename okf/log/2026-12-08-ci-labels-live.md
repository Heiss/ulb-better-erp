---
type: log-entry
date: 2026-12-08T21:25
kind: Fix
issues: []
---

The fragment check read the labels from the event payload, so a label
added after the push (such as `kein-changelog` on PR 146) never counted,
not even on a re-run. It now reads the labels of the pull request live
through the API, as it already did for the merge queue.
