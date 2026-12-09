---
type: log-entry
date: 2026-12-08T23:15
kind: Decision and code
issues: []
---

Claude, under the owner's delegation: `dependencies.yml` runs `cargo deny`
on main every day at 05:17 UTC and opens a `blocks-ci` issue when it is red;
the queue reads it as a nightly workflow. Cause: serde 1.0.229 was yanked
and every pull request failed the same check at once.
