# Changelog fragments

Every pull request that users can notice adds one file here, or changes the
fragment of its feature that is still here. The release pull request
bundles all files into a German section of `CHANGELOG.md` and removes them
(`okf/ops/workflow.md`).

- One file per change, named after it: `changes/mail-tickets.md`.
- A pull request that extends a feature whose fragment is still here
  changes that fragment instead of adding a second one.
- German, written for users: what changes for them, no code, no internals.
  At most 300 characters, no headings.
- `art` is `neu`, `geändert` or `behoben`.
- `warum` is mandatory (CHG-01, owner 2026-12-09): one line, German, why
  the change was made or what it fixes for the reader: the problem, the
  request or the risk behind it. 20 to 300 characters, ends with `.`, `!`
  or `?`, not the text again, no placeholder. The release writes it as
  `Warum: ...` under the entry, and the app shows it in „Änderungen“
  (`okf/architecture/changelog.md`).

```markdown
---
art: neu
warum: Anfragen per Mail gingen bisher an Einzelne und blieben liegen, wenn diese fehlten.
---

Tickets lassen sich per Mail anlegen: eine Mail an die Teamadresse wird
zum Ticket im Raum des Teams.
```

`cargo xtask check-changes` checks the form, also the `Warum:` line of
every entry in `CHANGELOG.md`. A pull request that changes
`src/`, `resources/`, `database/` or `crates/bundles/` needs a fragment or
the label `kein-changelog` (CI job "Changelog fragments").
