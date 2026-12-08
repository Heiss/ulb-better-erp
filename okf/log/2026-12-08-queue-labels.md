---
type: log-entry
date: 2026-12-08T19:30
kind: Fix
issues: [6]
---

The merge queue dropped #117: a `merge_group` event carries no labels, so
the fragment check never saw `kein-changelog`. The job "Fragments and OKF
log" now reads the labels of the pull request named in the queue branch.
