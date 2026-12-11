---
type: log-entry
date: 2026-12-10T08:00
kind: Decision and code
issues: [240]
---

Statement on accessibility (#240): page `/barrierefreiheit`
(`src/http/handlers/accessibility.rs`, a core view, no edit of a central
list), reachable signed out. It names BITV NRW, EN 301 549 V4.1.1 and
WCAG 2.2 AA, the status "teilweise vereinbar", the WCAG criteria that the
matrix marks [U] or with an open issue (German texts in `de.ts`, checked
equal to `okf/design/wcag.md` by DS-A11Y-09), and the NRW Ombudsstelle.
`AccessibilityLink` puts "Barrierefreiheit" at the end of the navigation
and of `main` on pages without the shell (DS-LAY-05, WCAG 3.2.6; static
check plus the page walk). [E] owner 2026-12-10 05:31 UTC: the feedback
form comes with the tickets bundle (#48), no own list meanwhile; EN 301 549
12.2.2 stays [U] until then.

The page walk's theme check of body and main is now polled for up to 5 s
after the reload: on a busy machine it read a transparent body before the
stylesheet applied (7 of 118 cases once). A wrong surface still fails.
