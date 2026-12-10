---
type: Design
title: Design tokens
description: Colour roles, light and dark theme, type, spacing, radius and motion of the web client, with their checks.
tags: [ui, design-system, tokens, theme]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-09T14:00:00Z }
sources:
  - id: req
    resource: uploads/Anforderungen_Stakeholder-Plattform.md
    title: UX-02 light by default, switch, never the system mode; UX-04 not technical
---

Source of truth: `resources/js/ui/tokens.ts` (roles),
`resources/css/app.css` (font, `dark` variant, body colours),
`resources/js/shell/theme.ts` (switch). Tailwind 4 default scales.

# Colour roles [D]

| Role | Family | Used for today |
|---|---|---|
| neutral | `zinc` | surfaces, text, borders, hover backgrounds |
| accent | `sky` | primary action, reference badge, switch on, progress bar (`#0369a1` = sky-700 in `app.tsx`) |
| danger | `red` | validation messages, V3 band |
| notice | `amber` | status notes (`role="status"`) |
| fixed | `white`, `black`, `transparent`, `current`, `inherit` | text on accent/danger, backdrop |

No success colour exists yet (planned when a bundle needs one; add a role
to `tokens.ts` and this table in the same PR).

| Surface | Light | Dark |
|---|---|---|
| canvas (`body`, shell) | `bg-zinc-100 text-zinc-900` | `bg-zinc-950 text-zinc-100` |
| panel (navigation, chat, phone header) | `bg-white` | `bg-zinc-900` |
| sheet (content of a page) | `bg-white`, border `zinc-200`, `rounded-lg` | `bg-zinc-900`, border `zinc-700` |
| border | `zinc-200` / `zinc-300` (fields) | `zinc-700` / `zinc-600` |
| muted text | `zinc-600` / `zinc-700` | `zinc-400` / `zinc-300` |
| primary action | `bg-sky-700 text-white`, hover `sky-800` | same |
| current navigation entry | `bg-sky-100 text-sky-900` | `bg-sky-950 text-sky-100` |
| message | `text-red-700` | `text-red-300` / `red-400` |
| status note | `amber-50` / border `amber-300` | `amber-950` / border `amber-700` |

Canvas, panel and sheet are the class lists of `resources/js/ui/surfaces.ts`.

# Rules

| ID | Rule | Check | Metrics | Scenarios |
|---|---|---|---|---|
| DS-COL-01 | No arbitrary colour (`bg-[#…]`, `text-[…]`); colours come from the scales | CI `design-rules.test.ts` | AXE | all |
| DS-COL-02 | Only the families of the roles above | CI `design-rules.test.ts` | AXE | all |
| DS-COL-03 | A light background (white, shade ≤ 200), light border (≤ 300) or dark text (black, ≥ 600) has a `dark:` partner with the same variant in the same class list; a colour meant for both themes is written twice (`bg-white dark:bg-white`) | CI `design-rules.test.ts` | AXE | dark-mode |
| DS-COL-04 | Text and controls reach WCAG contrast (4.5:1 text, 3:1 large text and UI parts) in both themes | CI axe in `shell.spec.ts` (shell pages, light + dark), `spaces.spec.ts`, `references.spec.ts`; all pages: `design-walk.spec.ts` | AXE | dark-mode, sign-in |
| DS-THM-01 | Light by default; dark only by the switch; never the system mode; choice kept (`ulb.theme`) and applied before the first render | CI `theme.test.ts`, `shell.spec.ts` "light by default, ignores the system mode"; every page light and dark: `design-walk.spec.ts` | TS, CLS | dark-mode |
| DS-THM-02 | Every page follows the theme, pages without the shell too (sign-in, second factor, error) | CI DS-COL-03 (static); browser: `design-walk.spec.ts` | AXE | dark-mode, sign-in |
| DS-THM-03 | `color-scheme` follows the theme (`html.dark` → `dark`), so native controls, scrollbars and the default focus outline match the page | CI `standards.test.ts` (CSS); computed value: #239 | AXE | dark-mode |

| DS-SUR-01 | Three surfaces: a grey canvas, white panels at its edges, a white sheet for content; each with its dark partner; `body` has the canvas colours | CI `surfaces.test.ts`; contrast on them: DS-COL-04 | AXE, CLS | all |
| DS-SUR-02 | The content of a page sits on a sheet: shell pages through `Page`, pages without the shell on their own | CI `surfaces.test.ts` | L | all |
| DS-SUR-03 | A page never paints a whole screen itself (`min-h-screen` with a background); the canvas comes from `body` | CI `surfaces.test.ts` | AXE | dark-mode |

Finding when the check was built (2026-12-09): sign-in, second factor and
error page kept the skeleton's hard-coded `#1b1b18` colours and a white
page in dark mode. Fixed in the same PR; DS-COL-01..03 keep it fixed.

# Type, spacing, radius, motion

| ID | Rule | Check | Metrics | Scenarios |
|---|---|---|---|---|
| DS-TYP-01 | System font stack (`--font-sans` in `app.css`), no web fonts (nothing to load, LCP) | [U] review; a web font would show in #229's CSS size | LCP | all |
| DS-TYP-02 | Page title `text-2xl font-semibold` (only through `Page`), section `text-lg font-semibold` as `h2`, small print `text-sm` | DS-LAY-02 for the h1; sizes [U] review | L, KLM | all |
| DS-SPC-01 | Spacing in Tailwind steps (`p-3`, `gap-2` …), no arbitrary spacing except the shell grid columns (`16rem`, `20rem`, `3rem`, `85%`) | [U] review; arbitrary colour is CI, arbitrary spacing is not checked [D] (grid needs it) | CLS | - |
| DS-RAD-01 | `rounded-md` for controls and cards, `rounded-full` for the switch, `rounded-lg` for dialogs | [U] review | - | - |
| DS-MOT-01 | Motion only as `transition` on state change (switch); no animation that blocks input | [U] review; INP catches blocking work | INP | dark-mode |
| DS-MOT-02 | With `prefers-reduced-motion: reduce` every transition and animation is off (WCAG 2.3.3, AAA, adopted: one CSS block; EN 301 549 5.2) | CI `standards.test.ts` (CSS); effect: #239 | INP | dark-mode |

# From the design study [D]

The owner liked the look of an earlier clickable prototype of the platform
(upload of 2026-12-10, "das Design ganz schick"). Compared with this
system on 2026-12-10; taken over is what keeps every rule above and the
standards of [Standards](/design/standards.md):

| Element of the prototype | Here | Why |
|---|---|---|
| Grey page, white navigation, chat and cards | taken: DS-SUR-01..03 | contrast checked by axe on every page in both themes |
| Icons before navigation entries | taken: `Icon`, DS-ICO-01 | decoration beside the text, hidden from assistive technology |
| Current entry tinted with the accent, group heading not in capitals | taken: DS-NAV-02 | text plus tint, never colour alone; capitals read worse (BITV, plain language) |
| ID badges as tinted monospace chips, short info then "Groß öffnen" | was already so (DS-REF-01/02) | same owner requirement WI-03 |
| Light by default, dark by a switch, never the system mode | was already so (DS-THM-01) | UX-02 |
| Chat on the right, collapsible, never covered | was already so (DS-CHT-01) | WI-02, CHT-02 |
| Status chips in green, amber, red, violet | not yet: a `success` role comes with the first bundle that needs it; violet for code with the flows (#81) | no unused colour role (DS-COL-02) |
| IBM Plex Sans and Mono as web fonts | not taken **[E]** (owner, 2026-12-10: "Systemschrift behalten") | DS-TYP-01: no web font to load; loading it from a font service would also send every visitor's address to a third party |
| 14 px base size, 11.5 to 12.5 px small print | not taken | body text stays at the browser default (16 px), small print `text-sm`; resize and reflow (WCAG 1.4.4, 1.4.10) are checked on these sizes |
| Search and theme switch in a top bar | not taken | DS-NAV-01: search at the top left, as the owner rated it in round 1C |
| Primary action as a black button | not taken | DS-CMP-05: the one primary action is accent filled; a second filled colour blurs it |
| Toasts above the content, with "Rückgängig" | open: DS-FBK-04 binds whoever builds notifications | a toast must not cover the chat or a focused control, and needs enough time (WCAG 2.2.1) |
