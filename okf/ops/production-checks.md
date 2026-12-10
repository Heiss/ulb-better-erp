---
type: Policy
title: Production checks and security headers
description: What the application refuses or adds in production - debug page refused, security headers on every response - and the tests that hold it.
tags: [ops, security, production, headers]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-10T13:50:00Z }
---

# Rules

* **[V]** `APP_DEBUG=true` stops the start unless `APP_ENV` is `local`
  or `testing` (#267): the framework's debug page shows backtraces and
  source paths. Rule: `src/config/production.rs`; boot test
  `debug_in_production_stops_the_start` in `tests/security_headers.rs`.
  Same pattern as the Secure cookie check of #204 ([Docker](/ops/docker.md)).
* **[V]** Every response carries security headers (#267): the framework's
  `X-Frame-Options: SAMEORIGIN` and `X-Content-Type-Options: nosniff`,
  plus ours from `src/http/middleware/headers.rs` (global middleware,
  first of all): `Referrer-Policy: same-origin`, a `Permissions-Policy`
  denying camera, microphone, geolocation, payment and USB, and a
  `Content-Security-Policy` with `frame-ancestors 'self'; base-uri 'self';
  object-src 'none'`; `Strict-Transport-Security: max-age=31536000` only
  with an https `APP_URL` (no `includeSubDomains`: other hosts of the
  domain are not ours). A header the response already set wins. A strict
  `script-src` follows with #272.

# Checks

| Rule | Check |
|---|---|
| Headers on every response | `every_response_carries_the_security_headers` walks fixed pages, errors, the static files, `/mcp`, every registered command over REST and every registered view prefix; `an_https_application_also_sends_hsts` |
| `/up` is the one exception | The framework answers it before any middleware; the same test pins it as a page without form or script |
| No debug page in production | `debug_in_production_stops_the_start`, unit test `debug_runs_only_in_development` |
