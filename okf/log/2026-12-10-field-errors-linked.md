---
type: log-entry
date: 2026-12-10T06:40
kind: Code
issues: [228]
---

Field errors linked to their field (#228, DS-FRM-02): new `FieldError` in
`resources/js/ui/controls.tsx` renders the `role="alert"` message with an
id; `Field` takes `errorId` and sets `aria-describedby` while it shows an
error. The type requires `errorId` with `error`, and a field with an error
but an empty `errorId` throws. Sign-in, second factor and the link form
of the reference page use it; the reference page's hand-written link is
gone. `design-rules.test.ts` refuses `role="alert"` outside `FieldError`
and no longer reads `*.test.tsx` as components. The e2e sign-in test
reads the message as the field's accessible description.

The rule found two field errors merged meanwhile (file upload, chat
message), now `FieldError` too; a message about the page (chat load failed)
uses the new `Alert`.
