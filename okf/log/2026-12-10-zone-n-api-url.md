---
type: log-entry
date: 2026-12-10T01:10
kind: Decision and code
issues: [213]
---

Zone V3 reaches N's API at its own address: the optional V3 setting
`ZONE_N_API_URL` (default `ZONE_N_URL`), so the browser link back and the
server-to-server address can differ, as in Compose (browser at
`http://localhost:8000`, V3's server only through the gateway
`http://172.30.231.1:8000`). [V] by Claude: plain `http://` is allowed
there also on private IP address literals (RFC 1918, `fc00::/7`), never on
names; the browser link keeps the old rule. Zone N refuses the variable
like every V3 setting. New operator command `zone:n-api <path>` in V3; the
Compose smoke in the CI job "Docker image" now issues a real reader token
in N and reads `/api/org/kinds` from `app-v3`. Pages:
[zones](/architecture/zones.md), [Docker](/ops/docker.md).
The first CI run found that N in production answers `400` for a host
other than its `APP_URL`'s; V3 therefore sends the `Host` of `ZONE_N_URL`
to the internal address (`host_header`, tested in core and in
`tests/zones_v3.rs`; reproduced locally with the production N binary).
