---
type: log-entry
date: 2026-12-11T05:50
kind: Update
issues: [259, 279]
---

The transitional hotspot lines for the OKF directory indexes and the log
index are gone from `merge-conflicts.txt`: every pull request opened
before the fixed indexes (#259, #279) is merged or closed, except the
draft #263, and the conflict report shows these files conflicting
nowhere. The indexes are fixed text now, so new pages never edit them.
