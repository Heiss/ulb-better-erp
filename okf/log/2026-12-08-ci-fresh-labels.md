---
type: log-entry
date: 2026-12-08T21:45
kind: Fix
issues: []
---

PR 145 got its label `kein-changelog` seconds after it was opened; the job
"Fragments and OKF log" had already read the labels from the event, and a
re-run keeps the event, so it stayed red. The job now reads the pull
request's current labels from the API.
