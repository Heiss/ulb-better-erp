---
type: log-entry
date: 2026-12-11T09:50
kind: Fix
issues: [304]
---

The queue kept listing the red scheduled mutation run of 2026-12-10 as
stage-1 work although its cause (a lost hosted runner) is answered by
`mutation-rerun.yml` (#311) and no scheduled night has run since. The queue
now reads the newer of the last scheduled run and the last run started by
hand on `main`, so a run by hand that checks a fix clears the entry; every
nightly workflow must keep `workflow_dispatch`. Page:
[work queue](/ops/queue.md).
