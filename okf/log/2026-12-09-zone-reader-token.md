---
type: log-entry
date: 2026-12-09T09:40
kind: Decision and code
issues: [159]
---

Zone V3 reads zone N through N's API with a read-only technical account
(design point 3 of [zones](/architecture/zones.md)). Built in the core
ahead of the general API tokens (#89), decided by Claude under owner
delegation: account kind `technical` (never signs in, read-only), one
SHA-256-hashed token per account issued by `zone:reader-token` in zone N,
`GET` commands only on REST and MCP (checked in `registry::execute`),
`ZONE_N_API_TOKEN_FILE` required and readable at V3's start, V3 client
`zones::n_api::get` only below `ZONE_N_URL/api/`.
