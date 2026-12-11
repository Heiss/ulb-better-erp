---
type: log-entry
date: 2026-12-11T08:30
kind: Feature
issues: [31]
---

Chat, server part of CHT-05: `@` mentions with in-app notification. A
message lists mentioned account ids; each must be a member of the space's
team whom the writer sees and be named as `@Name` in the text, at most 10
(`rules::check_mentions`). New table `chat_mentions`, commands
`chat.members`, `chat.mentions.index`, `chat.mentions.read`; the demo set
mentions one person. Tests: `tests/chat_mentions.rs`, crate rules tests.
The browser part (artifact context, switch, `/` `#` `@` in the input)
follows. Page: [chat](/architecture/chat.md).
