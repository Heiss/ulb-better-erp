---
type: log-entry
date: 2026-12-10T12:40
kind: Code
issues: [267]
---

Production readiness review of 2026-12-10: security headers on every
response and no debug page outside development. Global middleware
`src/http/middleware/headers.rs` (Referrer-Policy, Permissions-Policy, a
CSP without script rules, HSTS with an https `APP_URL`); start check
`src/config/production.rs` refuses `APP_DEBUG=true` unless `APP_ENV` is
`local` or `testing`. Generic test `tests/security_headers.rs` walks every
registered command and view, so later bundles are covered. The unused
scaffold middleware `example_middleware` is gone. Rules in
okf/architecture/identity.md. Other findings of the review became issues #268 to
#272.
