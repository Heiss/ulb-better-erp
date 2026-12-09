---
type: log-entry
date: 2026-12-09T09:30
kind: Decision and code
issues: [160]
---

Zone V3 gets its own Compose profile (`v3`: image with `FEATURES=zone-v3`,
database, secrets volume, network), both zones run behind a Caddy proxy at a
fixed address, and `TRUSTED_PROXIES` names exactly that address. Decided by
Claude under the owner's delegation: trusted proxies are single addresses
only; a proxy inside `ZONE_V3_ALLOWED_IPS` stops the start (fail closed when
a proxy drops `X-Forwarded-For`); zone V3 publishes on the host's loopback
only and is not part of `demo.env`. New checks: `cargo xtask compose-zones`,
the zone V3 smoke in the CI job "Image" (N reaches nothing of V3, forged
`X-Forwarded-For` gets 403). Open: egress limits of V3 (firewall or Helm).
