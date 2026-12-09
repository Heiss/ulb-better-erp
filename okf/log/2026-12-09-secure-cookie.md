---
type: log-entry
date: 2026-12-09T12:10
kind: Code
issues: [204]
---

Production start refused when the session cookie would not be `Secure`
on a non-loopback `APP_URL` (finding of the security audit 2026-12-09).
Rule in `crates/core/src/secure_cookie.rs`, start check in `src/app.rs`,
boot tests in `tests/secure_cookie.rs`; settings in okf/ops/docker.md.
[D] `staging` stays unchecked, as the issue names only `production`;
the app mirrors laravel-rust 0.2's cookie rule (`SESSION_SECURE_COOKIE`,
else `APP_URL` starting with `https://`), pinned by a boot test that
reads the `Secure` attribute of the real `Set-Cookie` headers.
