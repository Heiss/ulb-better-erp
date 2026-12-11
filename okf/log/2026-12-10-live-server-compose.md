---
type: log-entry
date: 2026-12-10T12:30
kind: Decision and code
issues: [277]
---

Live server of Q14 [E] in Compose: Sockudo 5.3 (Pusher-compatible, Rust,
MIT, scales over Redis) as `live` with `redis`, both read-only with memory
limits; key, secret and Redis password from `secrets:init` [V]. The proxy
of zone N routes `/app/...` to `live`, so the browser connects to the
page's own origin and gets only the public key, at run time, as the shared
prop `live`; `VITE_REVERB_*` are gone, the image is the same for every
installation [V]. `ulb live:check` publishes a test event; the CI Compose
smoke subscribes through the proxy and must receive it. Generic check
`cargo xtask compose-secrets`: no service reads a secret file that
`secrets:init` does not write, and every `NAME_FILE` of the app image is
one the binary resolves (a missing `REVERB_APP_SECRET` in `SECRET_NAMES`
would have left the secret empty without a word). Zone V3 keeps reloading.
