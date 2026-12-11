---
type: Design
title: WCAG 2.2 and EN 301 549 conformance matrix
description: Every WCAG 2.2 A/AA criterion and the EN 301 549 V4.1.1 clauses beyond WCAG that apply to the web client, with rules, check status and gaps; checked by DS-STD-01.
tags: [ui, accessibility, wcag, en-301-549, bitv, conformance, checks]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-10T01:00:00Z }
sources:
  - id: wcag22
    resource: https://www.w3.org/TR/WCAG22/
    title: WCAG 2.2 (55 A/AA criteria; 4.1.1 Parsing removed)
  - id: en301549
    resource: https://www.deque.com/blog/en-301-549-v4-1-1-is-final-what-changed-what-it-means-and-what-you-should-do/
    title: EN 301 549 V4.1.1, clause 9 = WCAG 2.2 AA
  - id: standards
    resource: /design/standards.md
    title: Why these standards
---

# How to read and keep this page

One row per criterion. **Status**: `CI` (at least one named rule is
checked in the CI Gate today), `#N` (the check is planned in issue N),
`[U]` (no deterministic check; reason in the note), `n/a` (the client has
no such content; the note says what would change that). A bundle that
brings such content turns its row into a rule with a check in the same PR.

`resources/js/ui/standards.test.ts` (DS-STD-01) parses both tables: the
criterion list and levels are fixed in the test from [wcag22], every
DS-ID must exist on a design page, a `CI` row must name a rule whose check
cell says CI, a `#N` row a rule whose check cell names #N. The statement
on accessibility (`/barrierefreiheit`, DS-A11Y-09) lists exactly the WCAG `[U]` and `#N` rows.

`CI` does not mean conformant: most checks cover the pages they visit.
`design-walk.spec.ts` (#226) runs axe on every page the server lists.

# WCAG 2.2 (EN 301 549 clause 9)

| SC | Level | Criterion | Status | Rules | Note |
|---|---|---|---|---|---|
| 1.1.1 | A | Non-text Content | CI | DS-A11Y-01, DS-CMP-03 | axe `image-alt`, `button-name`; no raster images today |
| 1.2.1 | A | Audio-only and Video-only (Prerecorded) | n/a | | No media in the client; a bundle that plays media adds rules |
| 1.2.2 | A | Captions (Prerecorded) | n/a | | as 1.2.1 |
| 1.2.3 | A | Audio Description or Media Alternative (Prerecorded) | n/a | | as 1.2.1 |
| 1.2.4 | AA | Captions (Live) | n/a | | No live media; telephony bundle is audio only and outside the web client |
| 1.2.5 | AA | Audio Description (Prerecorded) | n/a | | as 1.2.1 |
| 1.3.1 | A | Info and Relationships | CI | DS-A11Y-06, DS-FRM-01, DS-LAY-02, DS-TBL-01 | Landmarks, labels, headings, table headers |
| 1.3.2 | A | Meaningful Sequence | CI | DS-A11Y-02 | DOM order = reading and focus order |
| 1.3.3 | A | Sensory Characteristics | [U] | DS-EMP-01 | Texts may name a place ("links") only together with the name of the thing; review |
| 1.3.4 | AA | Orientation | CI | DS-A11Y-08 | Nothing locks orientation today |
| 1.3.5 | AA | Identify Input Purpose | CI | DS-FRM-06 | `autoComplete` on e-mail, password, one-time code |
| 1.4.1 | A | Use of Color | CI | DS-FBK-01, DS-NAV-02, DS-BRD-01 | Text or role besides colour; current-page style by review |
| 1.4.2 | A | Audio Control | n/a | | No audio |
| 1.4.3 | AA | Contrast (Minimum) | CI | DS-COL-04 | axe light and dark |
| 1.4.4 | AA | Resize Text | CI | DS-A11Y-04 | |
| 1.4.5 | AA | Images of Text | [U] | DS-TYP-01 | No images at all today; review |
| 1.4.10 | AA | Reflow | CI | DS-LAY-04, DS-A11Y-04 | |
| 1.4.11 | AA | Non-text Contrast | CI | DS-COL-04 | Borders and switch; focus outline in forced colours by the preference walk |
| 1.4.12 | AA | Text Spacing | CI | DS-A11Y-08 | |
| 1.4.13 | AA | Content on Hover or Focus | [U] | DS-REF-02 | Short info opens on press, not on hover; a tooltip bundle adds a check |
| 2.1.1 | A | Keyboard | CI | DS-A11Y-02, DS-BRD-02 | |
| 2.1.2 | A | No Keyboard Trap | CI | DS-CMP-04, DS-A11Y-02 | Native `<dialog>`; Escape and focus return in the keyboard walk |
| 2.1.4 | A | Character Key Shortcuts | n/a | | No single-key shortcuts; a bundle adding one makes it switchable |
| 2.2.1 | A | Timing Adjustable | [U] | DS-FRM-05 | Session lifetime can end a form; input kept on failed submit; no warning before expiry yet |
| 2.2.2 | A | Pause, Stop, Hide | [U] | DS-MOT-01, DS-MOT-02 | No auto-moving content; chat updates are the main content of its column (essential); review |
| 2.3.1 | A | Three Flashes or Below Threshold | CI | DS-MOT-02 | Only short transitions, off with reduced motion |
| 2.4.1 | A | Bypass Blocks | CI | DS-A11Y-06 | Landmarks (ARIA11) |
| 2.4.2 | A | Page Titled | CI | DS-LAY-02 | |
| 2.4.3 | A | Focus Order | CI | DS-A11Y-02 | |
| 2.4.4 | A | Link Purpose (In Context) | CI | DS-CMP-03 | |
| 2.4.5 | AA | Multiple Ways | CI | DS-NAV-01, DS-NAV-04 | Navigation plus search |
| 2.4.6 | AA | Headings and Labels | CI | DS-LAY-02, DS-FRM-01, DS-TYP-02 | |
| 2.4.7 | AA | Focus Visible | CI | DS-A11Y-07, DS-A11Y-02 | Static: no outline removed; browser: keyboard and preference walks |
| 2.4.11 | AA | Focus Not Obscured (Minimum) | CI | DS-CHT-01, DS-A11Y-02 | Chat never covers; keyboard walk checks every focused control; V3 band not walked |
| 2.5.1 | A | Pointer Gestures | n/a | DS-BRD-02 | No path gesture today; board drags get a single-press action (DS-BRD-02, #220/#222) |
| 2.5.2 | A | Pointer Cancellation | CI | DS-CMP-01 | Native buttons and links fire on release |
| 2.5.3 | A | Label in Name | CI | DS-CMP-03 | Visible text equals the accessible name or is shorter |
| 2.5.4 | A | Motion Actuation | n/a | | No device motion input |
| 2.5.7 | AA | Dragging Movements | n/a | DS-BRD-02 | No drag today; boards: DS-BRD-02 (#220/#222) |
| 2.5.8 | AA | Target Size (Minimum) | CI | DS-CMP-06, DS-A11Y-03 | |
| 3.1.1 | A | Language of Page | CI | DS-A11Y-05 | |
| 3.1.2 | AA | Language of Parts | [U] | DS-A11Y-05 | User content in other languages (wiki): #241 |
| 3.2.1 | A | On Focus | [U] | DS-CMP-01 | No focus handler changes context; review |
| 3.2.2 | A | On Input | [U] | DS-FRM-03 | Forms submit only by button; review |
| 3.2.3 | AA | Consistent Navigation | CI | DS-LAY-01, DS-NAV-01 | One shell on every page |
| 3.2.4 | AA | Consistent Identification | CI | DS-TXT-01, DS-CMP-03 | One text key per function |
| 3.2.6 | A | Consistent Help | CI | DS-CHT-01, DS-LAY-05 | Chat column and the link "Barrierefreiheit" at the same place on every page |
| 3.3.1 | A | Error Identification | CI | DS-FRM-02, DS-FBK-01 | |
| 3.3.2 | A | Labels or Instructions | CI | DS-FRM-01 | |
| 3.3.3 | AA | Error Suggestion | CI | DS-FRM-02, DS-FBK-03 | |
| 3.3.4 | AA | Error Prevention (Legal, Financial, Data) | [U] | DS-FRM-05 | No legal or financial transaction; capacity commits get undo with their bundle |
| 3.3.7 | A | Redundant Entry | [U] | DS-FRM-05 | Not asserted yet |
| 3.3.8 | AA | Accessible Authentication (Minimum) | CI | DS-FRM-06 | Password manager and paste allowed; one-time code autofill |
| 4.1.2 | A | Name, Role, Value | CI | DS-CMP-01, DS-CMP-03, DS-A11Y-01 | |
| 4.1.3 | AA | Status Messages | CI | DS-FBK-01 | |

# EN 301 549 V4.1.1 beyond WCAG

| Clause | Level | Requirement | Status | Rules | Note |
|---|---|---|---|---|---|
| 5.2 | - | Activation of accessibility features | CI | DS-THM-01, DS-MOT-02 | Theme switch; OS reduced-motion honoured |
| 7.1 | - | Caption processing technology | n/a | | No video player |
| 11.8.1 | - | Authoring tools: content technology | n/a | | Wiki editor: #241 |
| 11.8.2 | - | Accessible content creation | n/a | | Wiki editor: #241 |
| 11.8.3 | - | Preservation of accessibility information in transformations | n/a | | Wiki storage in GitLab: #241 |
| 11.8.4 | - | Repair assistance | n/a | | Wiki editor: #241 |
| 11.8.5 | - | Templates | n/a | | Wiki templates: #241 |
| 12.1.1 | - | Accessibility and compatibility features (documentation) | CI | DS-A11Y-09 | Statement on accessibility at `/barrierefreiheit` |
| 12.2.2 | - | Information on accessibility and compatibility features (support) | [U] | DS-A11Y-09 | Feedback form follows with tickets (#48); the statement names the way meanwhile |
