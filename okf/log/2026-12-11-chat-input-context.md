---
type: log-entry
date: 2026-12-11T12:00
kind: Feature
issues: [31]
---

Chat, browser part of CHT-04/05: an artifact page opens its thread
(prop `chat` from the badge's space), switch between space chat and
thread, prefilled `#<id>`, `/raum` `/thread` `/hilfe`, `#` and `@`
suggestions, unread mentions list. New generic test: every template UI
id keeps the bridge naming rule (`ui-ids.test.ts`); the desk rule in
`e2e/tests/desks.spec.ts` no longer depends on the quote style. E2E:
`e2e/tests/chat-context.spec.ts`. Page: [chat](/architecture/chat.md).
