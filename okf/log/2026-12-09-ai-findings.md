---
type: log-entry
date: 2026-12-09T08:30
kind: Decision
issues: [193]
---

Findings of UX scenario runs become GitHub issues labelled `ai-finding`
(`scenarios -- --findings <run> --file`), idempotent by fingerprint,
sanitised to IDs, codes and numbers. Claude decided [D]: the tool never
closes an issue on its own; it reports findings that no longer reproduce.
