---
type: log-entry
date: 2026-12-11T01:30
kind: Update
recurring: dependency-review
---

Dependency review of main at 6a92d8b (first run of the task).

- Renovate: no pull request and no Dependency Dashboard ever, although
  `renovate.json` exists: the Renovate app is not installed (owner setting 3
  in [CI](/ops/ci.md)). New check: job "Renovate runs" in
  `dependencies.yml`, `cargo xtask renovate-alive` (tests in
  `crates/xtask/src/renovate.rs`), fails daily and opens one `frage-owner`
  issue until the dashboard is fresh.
- `deny.toml`: no advisory, ban or licence exception; no Trivy ignore in the
  repository. Nothing to justify.
- `laravel-rust` 0.3.0 (2026-12-08; we use 0.2.0): breaking, needs the
  owner's approval like every 0.x minor ([Laravel](/ops/laravel.md)). Its
  upgrade guide: CSRF mismatch answers `403` + `X-CSRF-Error:
  token-mismatch` instead of `419` (our `Error.tsx` and the load test
  expect 419); `sqlx` removed, `AnyTransaction` becomes `Transaction` (23
  files, mostly migrations), `db::sqlx::AssertSqlSafe` moves to `db::`
  (tests), `AnyRow` to `Row` (`src/http/metrics.rs`), `tests/events.rs`
  opens a second session through `sqlx` directly; API routes answer
  unknown URIs with JSON 404 and wrong methods with JSON 405; idle
  connections close after 75 s (`SERVER_IDLE_TIMEOUT`).
- Rust toolchain: stable is 1.100.1 (2026-11-25), we pin 1.99.0, which
  `laravel-rust` 0.3 still allows (`rust-version = "1.99"`).
