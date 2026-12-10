---
type: log-entry
date: 2026-12-10T12:45
kind: Decision and code
issues: [279]
---

Two measures against shared lists (#279). The owner decided (12:17 UTC)
that every OKF directory index becomes a fixed text like the log index: it
names no page, only how to list them and the subdirectories, so a new page
never edits an index. New check `cargo xtask shared-files`: a pull request
fails when it edits a file that more than 5 of the last 40 merges edited,
unless `shared-files.txt` lists it with a reason (new lines need the owner).
