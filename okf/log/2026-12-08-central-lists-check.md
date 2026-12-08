---
type: log-entry
date: 2026-12-08T20:40
kind: Decision and code
issues: []
---

The core mod list kept conflicting between parallel slices (#137 with #113
and #135). New rule and check `cargo xtask central-lists`: a pull request
that changes a central list (core and app `mod` lists, route files) changes
nothing else but stubs and documentation; modules are declared first in a
small pull request of their own.
