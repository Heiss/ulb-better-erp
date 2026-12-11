---
type: log-entry
date: 2026-12-11T10:00
kind: Feature
issues: [29]
---

Chat bundle closing package (#29): sub-issues #30 and #31 closed; the
switch test (`the_switch_of_the_space_blocks_the_chat`, registry-wide
`every_switch_blocks_every_command_and_view_of_its_bundle`) and REST/MCP
parity (`rest_and_mcp_answer_alike` in `tests/chat.rs` and
`tests/chat_mentions.rs`) cover every command. CHT-03 (G5 in-app plus
mail) completed: a mention also records one mail through mail-gateway
(optional integration, only with the bundle on and SMTP set), naming only
the space (`rules::mention_mail`). Abuse section completed with C12
(mail leak) and C13 (markup). Pages: [chat](/architecture/chat.md),
[bundle dependencies](/architecture/bundle-dependencies.md).
