---
type: log-entry
date: 2026-12-10T14:00
kind: Decision and code
issues: []
---

The owner uploaded an earlier clickable prototype of the platform and
liked its look. Compared with the design system; taken over what keeps
its rules and WCAG 2.2 AA: grey canvas with white panels and a white sheet
per page (DS-SUR-01..03, `resources/js/ui/surfaces.ts`), icons before
navigation entries (DS-ICO-01, `Icon`), the current entry tinted with the
accent (DS-NAV-02). Not taken, with reasons in okf/design/tokens.md "From
the design study": web fonts, 14 px base size, search in a top bar, black
primary button. New check `resources/js/ui/surfaces.test.ts`; it found a
"✕" character standing in for an icon on the reference page (read aloud as
"multiplication x"), fixed. The theme test in `shell.spec.ts` compared the
background with the literal `rgb(255, 255, 255)` and now measures
lightness, so it holds for any canvas colour and notation.
