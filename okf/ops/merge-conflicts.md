---
type: Policy
title: Merge conflicts between open pull requests
description: How the CI measures merge conflicts between open pull requests, when it fails a pull request, and the ratchet file merge-conflicts.txt.
tags: [ci, merge-conflicts, ratchets, patterns]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T19:00:00Z }
---

# Goal

**[E]** The CI Gate measures how many merge conflicts exist between the open
pull requests. Two pull requests on the same thing may conflict; features
should conflict only minimally; the optimum is 0. When the value gets too
high, a design pattern brings it down (owner, 2026-12-08 18:25 UTC).

# Measurement

* `cargo xtask conflicts` lists the open pull requests (`gh api`), fetches
  their heads (`refs/pull/<n>/head`) and runs `git merge-tree --write-tree`
  on every pair (n·(n-1)/2 runs, each from their merge base). A pair
  conflicts when merge-tree reports a conflicted file that both pull requests
  edit in their own diff (`pulls/<n>/files`). A file that only one of them
  carries from a newer `main` is the other one's conflict with `main`, which
  it sees itself when it merges `main` (found 2026-12-08: #127 failed against
  #117 on `crates/core/src/lib.rs`, which #127 never edited).
* The report (job summary of the CI job **Merge conflicts**, or stdout
  locally) gives: conflicting pairs of all pairs, the files of each pair, and
  how often each file conflicts, most often first. That file list is where a
  pattern is needed.
* Conflicts of a pull request with `main` are not measured here: GitHub
  shows them, and the job "Detect changes" fails a head that does not
  contain its base.

# When it fails

* **[D]** A pull request fails when it conflicts with an **older** open
  pull request that is **ready for review**, in a file that is **not a
  hotspot**. Older = opened earlier (ties: lower number). Reason: the older
  pull request keeps its place and the newer one adapts (merges after it, or
  removes the shared edit with a pattern), so two pull requests never block
  each other and the merge queue cannot deadlock. A draft claims no place.
  Decided by Claude under the owner's delegation, 2026-12-08.
* **[D]** Everything else is reported, never failing: conflicts with newer
  pull requests, with drafts, in hotspots, and the total count. The total
  depends on pull requests the author does not control.
* **[D]** The job runs on `pull_request` only. The merge queue and `main`
  skip it; the CI Gate accepts that skip.

# Ratchet file `merge-conflicts.txt`

* `max-pairs <n>`: the ratchet of conflicting pairs across all open pull
  requests. The report says when the count is above it (find the file,
  apply a pattern) or below it (lower the line). Only the owner raises it
  (label `owner-review`), as with every ratchet ([CI](/ops/ci.md)).
* `hotspot <path>` (a trailing `/` covers a directory): a shared file that
  no pattern removes yet; its conflicts are reported, not failing. Each line
  names its reason. A line goes in the pull request that lands its pattern;
  the report names hotspots that conflict nowhere. New lines only by the
  owner.
* Start (2026-12-08 18:30 UTC, 3 open pull requests #4, #113, #114): 3 of 3
  pairs conflicted, all in `crates/xtask/src/main.rs` (the command list),
  plus `.cargo/mutants.toml` and `okf/ops/ci.md`. The first is removed by
  [registration by directory](/architecture/patterns/registration-by-directory.md);
  its hotspot line stays until the pull requests opened before it are
  merged.

# Limits

* **[U]** The result is a snapshot at the time the job ran. A pull request
  that turns red because of an older one turns green only by a new run, in
  practice when it merges `main` after the older one landed.
* **[U]** Pairwise merges from the merge base do not see a conflict that
  arises only when three pull requests come together.
