---
type: log-entry
date: 2026-12-09T09:00
kind: Code
issues: [175]
---

The view "Änderungen" (#175, [Changelog with reasons](/architecture/changelog.md)):
`build.rs` embeds `CHANGELOG.md`, `VERSION` and `changes/`; `src/changelog/`
parses them (pure, unit-tested), serves the page `/aenderungen` and the
command `core.changelog.list` (REST and MCP); the shared prop
`changelogNewest` drives the dot on the navigation entry. Found while
testing: the shell's scrolling work area was not reachable by keyboard on a
long page (axe `scrollable-region-focusable`); it is focusable now, and the
accessibility check of `e2e/tests/changelog.spec.ts` keeps it so.
