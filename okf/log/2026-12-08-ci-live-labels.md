---
type: log-entry
date: 2026-12-08T21:30
kind: Code
issues: []
---

The CI reads pull-request labels live from the API. Found on #150: the label
`kein-changelog` added after the run started was missed by the re-run, and
`owner-review` was never seen in the merge queue. A test forbids labels from
the event payload in any workflow.
