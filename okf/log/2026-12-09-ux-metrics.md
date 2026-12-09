---
type: log-entry
date: 2026-12-09T08:20
kind: Decision
issues: [192]
---

UX metrics of scenario runs built: task success, step efficiency,
lostness, dead ends, unexpected alerts, problems, time p75, KLM, LCP/INP/
CLS (web-vitals), axe WCAG 2.2 AA, server p95. Budgets in
`e2e/ux-budgets.json`, only tighten, checked in the E2E job. Claude
decided [D]: trusted pointer and keyboard input for the driver (INP needs
it); the login POST is slow on purpose and left out of the server p95.
First finding fixed: the search button is now visible for pointer users.
