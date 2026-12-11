---
type: log-entry
date: 2026-12-10T07:20
kind: Code
issues: [239]
---

Preference walk (#239): `e2e/tests/preferences-walk.spec.ts` opens every
page the server lists, signed in and out, desktop and phone, with the
user's own settings: forced colours (every focused control keeps an
outline, DS-A11Y-07), reduced motion (no element keeps a transition or
animation, DS-MOT-02), WCAG 1.4.12 text spacing (no control clips its
text or overlaps another, no sideways scroll) and portrait plus landscape
(DS-A11Y-08), and the dark theme's `color-scheme` (DS-THM-03). Proven to
bite: an `outline-none` logout button and an app.css without the
reduced-motion block. No finding on today's pages. WCAG 1.3.4 and 1.4.12
move to CI.
