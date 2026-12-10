---
type: log-entry
date: 2026-12-10T14:10
kind: Decision and code
issues: [283, 291]
---

The owner uploaded an earlier clickable prototype of the platform and
named it the preferred UI, to be followed with the standards for good UX
applied (2026-12-10 13:58 UTC). Taken over, each as a rule with a check:
grey canvas with white panels and a white sheet per page (DS-SUR-01..03,
`resources/js/ui/surfaces.ts`), icons before navigation entries (DS-ICO-01,
`Icon`), the current entry tinted with the accent (DS-NAV-02), a top bar
with the search and the theme switch (DS-NAV-01, changed), the primary
action filled with the ink colour (DS-CMP-05, `primaryAction`), body text
of 0.875 rem on a 1.5 rem line (DS-TYP-03). Adapted instead of copied:
pixels became rem; the line stays 24 px so a link on its own line remains
a full pointer target (the keyboard walk failed on the file list with a
21 px line). Not taken: web fonts (owner: keep the system font), print
smaller than 12 px. New check `resources/js/ui/surfaces.test.ts`; it found
a "✕" character standing in for an icon on the reference page. The theme
test in `shell.spec.ts` now measures lightness instead of comparing with a
literal white.
