## What changes

<!-- Closes #<issue> (an issue with a "Geklärt" comment; okf/ops/workflow.md) -->

## Checklist

- [ ] `Closes #<issue>` is above, or the label `kein-issue` (CI and docs only).
- [ ] Tests first: unit or feature tests for new logic, a Playwright test for every acceptance criterion a user can see.
- [ ] A changelog fragment in `changes/` or the label `kein-changelog`.
- [ ] Decisions in `okf/` as [E]/[V]/[U] with a source, and a new log file in `okf/log/`.
- [ ] A new bundle or rule: dependencies declared in `Bundle::depends_on`, on/off switch, abuse potential described on its OKF page.
- [ ] Reviewed with the code-review skill (`okf/ops/code-review.md`); every finding caught by a test first.
- [ ] No passwords, tokens, mail addresses or personal data.
