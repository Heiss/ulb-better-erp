---
type: Architecture
title: Changelog with reasons
description: The in-app view "Änderungen" - what changed in each version and why; the fragment schema with the mandatory reason; REST and MCP access.
tags: [changelog, release, ui, communication, core]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-09T07:30:00Z }
sources:
  - id: owner-0705
    resource: thread "Add changelog view with reasons", 2026-12-09 07:05 UTC
    title: "Changelog Ansicht in der Software die zeigt und erklärt, was geändert wurde, wie in Nova. Wichtig aber es muss auch das warum erklärt werden in den Texten."
  - id: reference
    resource: https://github.com/nova-imperium-game/nova-imperium/blob/0357cf0/okf/features/changelog.md
    title: nova-imperium, changelog in the game (read 2026-12-09)
---

# Requirements

| ID | Requirement | Enforced by |
|---|---|---|
| CHG-01 | **[E]** Every change users notice is explained with what changed **and why** ([owner-0705]): each fragment in `changes/` has the field `warum` | `cargo xtask check-changes` (CI job "Fragments and OKF log") |
| CHG-02 | **[E]** An in-app view shows the changes per version, like the reference ([owner-0705]) | feature and Playwright tests of the view |
| CHG-03 | **[D]** Each entry shows its reason under the text, marked "Warum:" | same |
| CHG-04 | **[D]** The changelog is readable over REST and MCP (`core.changelog.list`), like every command | registry parity test |
| CHG-05 | **[D]** A dot on the navigation entry until the view is opened, per device (browser storage, no migration), as the reference | Playwright test |
| CHG-06 | **[D]** A build that is not a release shows the coming version from `changes/` as "Noch nicht veröffentlicht" (test environment, the owner sees new work before a release) | feature test |
| CHG-07 | **[U]** A message to every user after an update, as the reference: comes with notifications (outbox + chat or mail) | issue, `idea` |

# Fragment schema [D]

```markdown
---
art: geändert
warum: Bisher musste jede Abteilung Verlängerungen per Mail anfragen; das kostete Tage.
---

Räume lassen sich jetzt direkt im Raum verlängern.
```

* `art`: `neu`, `geändert` or `behoben` (unchanged).
* `warum`: one line, German, 20 to 300 characters, ends with `.`, `!` or
  `?`, not the same as the text, no placeholder (`TODO`, `TBD`, `siehe`,
  `-`, `...`). It says the reason or benefit for the reader: which problem,
  which request, which risk. Deterministic checks cannot judge whether a
  reason is good; the review checks that ([code review](/ops/code-review.md)).
* Text (body): what changes, for users, at most 300 characters, no headings.

In `CHANGELOG.md` an entry is the text followed by an indented reason line,
so GitHub release notes read as one paragraph and the server can parse it:

```markdown
- Räume lassen sich jetzt direkt im Raum verlängern.
  Warum: Bisher musste jede Abteilung Verlängerungen per Mail anfragen; das kostete Tage.
```

# View [D]

* Core, not a bundle: it has no domain data, describes every bundle, and an
  on/off switch would hide the very information the owner wants for
  professional communication. Lives in the root application next to the
  shell (`src/changelog/`, page `Changelog`), route `/aenderungen`.
* Source: `CHANGELOG.md` and `VERSION` of the built commit and, outside a
  release, the fragments in `changes/`, read by the build script and
  embedded in the binary: the scratch image has no files to read, and the
  text always matches the code that runs.
* Order: newest version first; within a version Neu, Geändert, Behoben, by
  file name, as `cargo xtask release-prepare` writes them.
* Navigation entry "Änderungen" at the bottom of the left navigation;
  version and date per section ("Version 26.12.1 – 09.12.2026").
* Rendering: the server sends the parsed entries as data; the browser
  renders plain text (no Markdown, no HTML); a unit test refuses
  `dangerouslySetInnerHTML` anywhere in `resources/js`.
* Dot: the shared Inertia prop `changelogNewest` is the key of the newest
  version (`unreleased-<hash>` for the coming one, so a new fragment shows
  the dot again); the browser stores the seen key under
  `ulb.changelog.seen`.

# Where

`build.rs` (embedding), `src/changelog/` (`parse.rs` pure, `commands.rs`,
`views.rs`), `resources/js/pages/changelog/Index.tsx`,
`resources/js/shell/changelog.ts`; tests `tests/changelog.rs`,
`resources/js/shell/changelog.test.ts`, `e2e/tests/changelog.spec.ts`.

# Checks

| Rule | Check |
|---|---|
| CHG-01 | `cargo xtask check-changes`: `warum` present and valid |
| CHG-01 for released text | `cargo xtask check-changes` also parses `CHANGELOG.md`: every entry has its "Warum:" line (from the first release after this rule) |
| CHG-02..06 | `tests/changelog.rs`, `e2e/tests/changelog.spec.ts`, `resources/js/shell/changelog.test.ts` |
