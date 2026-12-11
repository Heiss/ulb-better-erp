---
type: log-entry
date: 2026-12-10T13:30
kind: Decision and code
issues: [42]
---

Second slice of bundle mail-gateway: platform appointments go into the
calendar of a function account (`MAIL_GATEWAY_CALENDAR`) through the EWS
adapter (create with invitations, overwrite on change, delete with
cancellation), driven by the outbox kind `mail.calendar`. The platform key
is stored on the Exchange item, so a lost answer never creates a second
item; the platform reads no calendar, so it shows only its own
appointments. Page: [mail gateway](/architecture/mail-gateway.md).
