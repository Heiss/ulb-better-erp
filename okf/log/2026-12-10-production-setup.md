---
type: log-entry
date: 2026-12-10T17:10
kind: Code
issues: [270]
---

Production setup on one host: compose.production.yaml on top of
compose.yaml, production.env.example, deploy/Caddyfile with TLS by ACME,
certificate files or Caddy's own CA, OIDC client secret as a Docker secret.
A public production start without the identity provider stops. Generic
file checks in tests/production_setup.rs, CI step "Production smoke".
Tested locally with Caddy 2.11: XFF replaced, 301 to https, files mode
with a real certificate. Page okf/ops/production.md.
