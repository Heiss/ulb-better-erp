---
type: log-entry
date: 2026-12-10T05:40
kind: Code
issues: [226]
---

Page walk of the design system (#226): `e2e/tests/design-walk.spec.ts`
reads the page routes from the server (`route:list --json`, same rule as
`tests/pages/mod.rs`: every GET route outside `/api/` and `/mcp`,
parameters filled with `1`, plus a path for the fallback) and checks each
page signed out and signed in, light and dark, on desktop and phone: axe
(WCAG 2.0 to 2.2 A/AA tags), reflow at 320 CSS px, and dark or light
surfaces of `body` and `main`. A unit test proves a new route is picked
up. Proven to bite: a white body in dark failed 12 pages. No finding on
today's pages. DS-A11Y-01, DS-A11Y-04, DS-LAY-04, DS-THM-02, DS-COL-04 and
WCAG 1.4.4, 1.4.10 move to CI.
