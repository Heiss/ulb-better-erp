---
type: log-entry
date: 2026-12-08T20:45
kind: Decision and code
issues: []
---

After a merge of main, conflict markers were committed in a Markdown file
(#11 thread); compilers catch them only in Rust and TypeScript. New check
`cargo xtask conflict-markers` over every tracked file in the CI job
"Fragments and OKF log"; a `=======` line counts only in a file that also
has a `<<<<<<<` or `>>>>>>>` marker.
