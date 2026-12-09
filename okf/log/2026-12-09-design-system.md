---
type: log-entry
date: 2026-12-09T14:00
kind: Decision and code
issues: [226, 227, 228, 229]
---

Design system in okf/design/ (owner request 2026-12-09 13:23 UTC): rules
`DS-<AREA>-<n>` for tokens, components, layout, navigation, forms, tables,
boards, feedback, accessibility and language, each with its check, UX
metrics and scenarios. Decided by Claude under the owner's delegation:
WCAG 2.2 AA as target, colour roles zinc/sky/red/amber in
`resources/js/ui/tokens.ts`, no screenshot comparison (binary baselines are
a merge-conflict hotspot). New check `resources/js/ui/design-rules.test.ts`;
it found hard-coded colours and no dark theme on sign-in, second factor and
error page, and an English framework message without title or h1 on the
error page; fixed. Planned checks: #226 page walk, #227 keyboard and pointer
walk, #228 linked field errors, #229 JS/CSS size budget.
