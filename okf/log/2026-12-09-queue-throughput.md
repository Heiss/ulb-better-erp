---
type: log-entry
date: 2026-12-09T07:50
kind: Decision and code
issues: []
---

The queue gave no new work with free builders. Causes: repair packages of
four red own pull requests took all 4 package places; pull requests only
waiting in the merge queue counted toward the 6; core `follow-up` issues
held back dependent bundles. [D] Fixed with tests, see
[Work queue](/ops/queue.md).
