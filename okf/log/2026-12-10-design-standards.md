---
type: log-entry
date: 2026-12-10T01:00
kind: Decision and code
issues: [239, 240, 241, 242]
---

Design system standards (owner request 2026-12-10 00:26 UTC): new pages
okf/design/standards.md (status and reason per standard: EN 301 549 V4.1.1
and WCAG 2.2 AA adopted, BITV NRW binding [V], ARIA APG, ISO 9241-110/11,
DIN 5008; DTCG 2025.10, KERN, GOV.UK, Carbon, Material as reference;
WCAG 3 rejected) and okf/design/wcag.md (all 55 WCAG 2.2 A/AA criteria
and the EN 301 549 clauses beyond WCAG with rules and status). New check
`resources/js/ui/standards.test.ts`: DS-STD-01 matrix complete and backed,
DS-FRM-06 autofill and paste on credential fields (3.3.8), DS-A11Y-07 no
removed focus outline, DS-MOT-02 reduced motion, DS-THM-03 colour scheme.
Findings fixed: no reduced-motion handling, and `color-scheme` stayed
light in the dark theme. Follow-ups: #239 preference walk, #240
statement on accessibility and feedback (BITV), #241 wiki editor as an
authoring tool (EN 301 549 11.8), #242 DTCG tokens (idea).
