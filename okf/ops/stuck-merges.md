---
type: Policy
title: Stuck merges
description: A pull request with auto-merge on and a green CI Gate that GitHub never puts into the merge queue is found every 30 minutes and gets one issue.
tags: [ci, merge-queue, process]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-11T00:30:00Z }
---

# What happened

PR 266 got auto-merge at 2026-12-10 14:39 UTC; its CI Gate turned green at
14:51 and it had no conflict. GitHub never added it to the merge queue (no
`merge_group` run for it), while six pull requests that asked later were
merged. The pull request looked finished, so nobody noticed for nine hours.
The cause inside GitHub is not known.

# Check

* **[D]** `.github/workflows/stuck-merges.yml` runs every 30 minutes (and by
  hand). It reads every open pull request through GraphQL and
  `cargo xtask stuck-merges` (`crates/xtask/src/stuck_merges.rs`) names
  each one that is not a draft, has auto-merge on, `mergeStateStatus`
  `CLEAN`, a newest CI Gate run that succeeded, is not in the merge queue,
  and has been so for more than 20 minutes (the later of the auto-merge
  request and the gate). The run is red and one issue "Pull requests ready
  but not in the merge queue" lists them; the run closes the issue when
  nothing is stuck.
* It only reports. A token of Actions cannot re-queue the pull request
  usefully: events it causes start no workflow, so the queue's CI would
  never run.

# Fix for a stuck pull request

Update its branch (`PUT /repos/{owner}/{repo}/pulls/{n}/update-branch`,
works without a push of one's own), then enable auto-merge again: the
update turns it off.
