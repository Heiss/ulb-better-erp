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

```markdown
---
art: neu
---

Tickets lassen sich per Mail anlegen: eine Mail an die Teamadresse wird
zum Ticket im Raum des Teams.
```

`cargo xtask check-changes` checks the form. A pull request that changes
`src/`, `resources/`, `database/` or `crates/bundles/` needs a fragment or
the label `kein-changelog` (CI job "Changelog fragments").
