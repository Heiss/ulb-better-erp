---
type: log-entry
date: 2026-12-10T07:30
kind: Decision and code
issues: [41]
---

First slice of bundle mail-gateway: SMTP out through the outbox (kind
`mail.send`, German templates, `Auto-Submitted` on every mail), Exchange
function mailboxes read through the EWS adapter by watermark without
changing the mailbox, each new mail stored once and handed to every
subscriber through the outbox (kind `mail.inbound`) for the bundle tickets
(#49). Loop protection marks robot mail. Operator commands with the
root-only key `mail_gateway.manage`. Open [U]: which login the
organisation's EWS accepts (Basic over HTTPS implemented). Page:
[mail gateway](/architecture/mail-gateway.md).
