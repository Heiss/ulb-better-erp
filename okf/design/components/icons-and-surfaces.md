---
type: Design
title: Icons and surfaces
description: Icon, the surface class lists and the primary action taken from the owner's design study; rules DS-ICO-01 and DS-CMP-05.
tags: [ui, components, icons, surfaces]
status: draft
generated: { by: claude-code/fable-5.2, at: 2026-12-11T03:30:00Z }
---

# Icons and surfaces (`resources/js/ui/`)

Taken from the owner's earlier design study (2026-12-10,
[Tokens](/design/tokens.md) "From the design study").

| Component | Role |
|---|---|
| `Icon` | one stroked icon by name (`icons` in `Icon.tsx`), 16 px, colour of its text, always `aria-hidden` |
| `surfaces.ts` | the class lists `canvas`, `panel`, `sheet` (DS-SUR-01) and `primaryAction` (DS-CMP-05) |

| ID | Rule | Check | Metrics | Scenarios |
|---|---|---|---|---|
| DS-ICO-01 | An icon is decoration: drawn only by `Icon`, hidden from assistive technology, next to a text or inside a control with its own name (WCAG 1.1.1); no character (`✕`, `»`, emoji) stands in for an icon | CI `surfaces.test.ts`; names: axe `button-name`, `link-name` in `design-walk.spec.ts` | AXE | all |
| DS-CMP-05 | One primary action per form or dialog, filled with the ink colour (`primaryAction` in `surfaces.ts`: black on light, white on dark) **[E]** (owner, 2026-12-10: as in the prototype); others neutral with a border; no page fills a control itself | CI `surfaces.test.ts` (filled controls only through `primaryAction`); "one per form" [U] review | SE, KLM | sign-in, team-capacity-commit |

DS-CMP-05 is stated here in its current form. The line in
[Components](/design/components.md) still says "accent filled"; that page is
a shared list (`shared-files.txt`), so this page carries the change and wins
where the two differ.
