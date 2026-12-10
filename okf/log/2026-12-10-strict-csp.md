---
type: log-entry
date: 2026-12-10T16:30
kind: Code
issues: [272]
---

Strict Content-Security-Policy for built assets (`src/http/csp.rs`,
`src/http/middleware/headers.rs`): scripts, styles, fonts, images and
connections from the own origin only, plus the live server's socket origin;
relaxed while the Vite dev server runs. Violation reports go to
`POST /csp-reports` (logged, capped, rate limited). Found while building it:
Inertia's progress bar injects an inline `<style>`; its rules moved to
`app.css`. Generic check: every Playwright test fails on a CSP violation in
the console (`cspGuard` in `e2e/tests/fixtures.ts`). Rules in
okf/architecture/identity.md.
