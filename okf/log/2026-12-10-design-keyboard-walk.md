---
type: log-entry
date: 2026-12-10T06:10
kind: Code
issues: [227]
---

Keyboard and pointer walk (#227): `e2e/tests/keyboard-walk.spec.ts` takes
the actions and fields of every page from the UI bridge, signed in and
signed out, light and dark, desktop and phone, plus one reference page
with badges. Tab from the top reaches every enabled action and field once,
in DOM order; the focused control looks different from its blurred state
and its centre is not covered; every enabled action is at least 24 x 24
CSS px unless inline in running text; a control that opens a dialog
closes it with Escape and gets the focus back. Proven to bite on a logout
button with `outline-none` and 16 px height. Lesson: an outline with
style `none` still changes its computed width and colour on focus, so
the comparison ignores them. No finding on today's pages.
