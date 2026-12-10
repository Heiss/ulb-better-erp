---
type: log-entry
date: 2026-12-10T06:30
kind: Decision and code
issues: [30]
---

First slice of bundle chat: a chat per space, a thread per artifact shown
as an expandable block in the space chat, the chat column filled with it,
live delivery over the space's private channel (Echo to Reverb, else reload
every 15 s). Everyone who sees a space reads and writes its chat [V].
Owner decision Q14 [E]: in production a self-hosted Pusher-compatible
server that scales over Redis; adding it to Compose is a follow-up. Page:
[chat](/architecture/chat.md).
