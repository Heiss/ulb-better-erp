# ULB-BETTER-ERP

Internal platform for the software engineering department of a scientific
library: work items and boards, wiki, people capacity planning and mail
ticketing, connected to GitLab as the development platform. Test
environment only.

Built with [Laravel for Rust](https://laravel.com/rust/docs) (beta):
Rust 1.99, PostgreSQL, Inertia with React and TypeScript.

## Run with Docker Compose

```shell
docker compose up -d                  # database, app, worker; app on http://localhost:8000
docker compose --env-file demo.env up -d   # demo instance: demo data, local accounts
docker compose run --rm app list      # every command of the `ulb` CLI
```

The first `up` builds the image and writes the secrets into the volume
`secrets`. Settings and limits: `okf/ops/docker.md`.

## Development

```shell
cp .env.example .env          # set DATABASE_URL
npm ci
cargo run -- migrate          # or: laravel migrate
laravel dev                   # or: npm run dev; app on http://127.0.0.1:8000
```

Checks, as the CI runs them:

```shell
cargo fmt --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace        # needs PostgreSQL (DATABASE_URL)
cargo xtask check-changes
cargo xtask check-log
npm run types:check && npm run check
```

The decisions live in the OKF bundle under `okf/`; start with `AGENTS.md`.

## License

MIT, see `LICENSE`. The application skeleton comes from
[laravel/rust](https://github.com/laravel/rust) (MIT), see
`THIRD_PARTY_NOTICES.md`.
