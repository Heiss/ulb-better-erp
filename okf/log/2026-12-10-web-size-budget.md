---
type: log-entry
date: 2026-12-10T07:00
kind: Code
issues: [229]
---

JavaScript and CSS size budget (#229, DS-PERF-01):
`resources/js/build/web-size.ts` reads the Vite manifest after
`npm run build`, sums the gzip size (level 9) of the entry chunk, its
static imports and their CSS, and fails the job "Frontend" over
`web_entry_js_gzip_bytes` or `web_css_gzip_bytes` in `budgets.json`,
printing both numbers. Measured 2026-12-10 05:00: 108,259 and 5,234
bytes; budgets start at + 10 % [D]: 119,085 and 5,757. Measured again
14:45 after the live chat client (Echo) landed: 127,413 JS, so the JS
budget starts at 140,154 (+ 10 %), CSS stays at 5,757. Against the base
branch's `budgets.json` a raised budget fails (ratchet); a loosening
needs the owner. Page chunks are loaded on demand and not counted.
