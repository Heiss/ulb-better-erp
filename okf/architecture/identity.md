---
type: Architecture
title: Identity - sign-in, accounts and sessions
description: How people sign in (OIDC, local accounts for test and demo), the account kinds staff, stakeholder and requester, sessions, throttling, and the red-team of the design.
tags: [architecture, security, identity, sign-in, sessions, core]
status: draft
generated: { by: claude-code/opus-5.5, at: 2026-12-08T18:45:00Z }
sources:
  - id: issue-8
    title: "Issue #8, core: Sign-in, accounts and sessions"
  - id: laravel-auth
    resource: https://github.com/laravel/rust-framework/tree/eb0a7ab/docs
    title: Laravel for Rust 0.2.0 - authentication.md, social-login.md, session.md, csrf.md, rate-limiting.md
---

# Requirements

| ID | Requirement | Marker |
|---|---|---|
| GRD-15, RCH-03 | Stakeholders work only through the platform and get no rights in GitLab groups; the platform acts for them | [E] (C6 in [Conflicts](/requirements/conflicts.md)) |
| TKT-11 | Requests without sign-in, by mail; the account model allows requesters | [E] |
| C6 | OIDC as the one sign-in port; local accounts for the test environment and the demo | [V] |

# Design

Code: rules in `crates/core/src/identity.rs` (framework-free), the rest in
the application crate, because only the application can register an
authentication guard ([bundles](/ops/bundles.md)).

* **Framework first [D]:** Laravel's session guard, `Auth::validate` and
  `Auth::login` (new session ID on sign-in), `logout` (new session ID and
  CSRF token), `PreventRequestForgery`, `rate_limit`, and social login for
  OIDC (state, PKCE, code exchange). Nothing of this is rebuilt.
* **Account kinds [D]** (`users.kind`): `staff`, `stakeholder`,
  `requester`. Only `staff` may hold GitLab rights
  (`AccountKind::may_hold_gitlab_rights`, to be used by gitlab-sync);
  requesters never sign in; an unknown stored value reads as `requester`.
  Roles and organisation units come from their own slices; the kind is not
  a role.
* **OIDC [D]:** one provider named `oidc`; `OIDC_AUTHORIZE_URL`,
  `OIDC_TOKEN_URL`, `OIDC_USERINFO_URL` (all or none, `https://` except
  localhost; an invalid setting stops the start), `OIDC_CLIENT_ID`,
  `OIDC_CLIENT_SECRET` or `OIDC_CLIENT_SECRET_FILE`. Profile from the user
  info endpoint. Without the settings the routes answer `404`.
* **First sign-in [D]:** creates a `stakeholder` without password, only with
  a verified address. A returning user is found by provider and subject,
  never by address. Staff is granted by an administrator (later: roles).
* **Local accounts [D]:** password sign-in only with
  `AUTH_LOCAL_ACCOUNTS=true` (default off; on in `.env.example`, test and
  demo). Created by `user:create <email> <name> --kind staff|stakeholder
  --password-file PATH` (or a prompt); at least 12 characters.
* **Sessions [D]:** the framework's database sessions; no "remember me"
  (a 400-day cookie would bypass the once-per-session second factor of the
  V3 zone, #16); Inertia history encryption, cleared on sign-out.
* **Shared prop:** `auth.user` = `{id, name, email, kind}` or `null`, built
  field by field, never the model.

# Red-team [D]

| # | Attack | Answer | Test |
|---|---|---|---|
| I1 | Session fixation: a session ID planted before sign-in | Sign-in regenerates the ID; the planted session stays a guest | `a_session_known_before_sign_in_is_not_signed_in` |
| I2 | CSRF on sign-in or sign-out | `PreventRequestForgery` in the web group (Sec-Fetch-Site or token); sign-out is POST only | framework; e2e posts with the XSRF token |
| I3 | Password guessing | Failures count against address+IP 5/min, IP 50/min, address 20/h; success clears only address+IP | `five_failures_a_minute_...`, `a_success_clears_only_...` |
| I4 | Account takeover through the IdP by address (IdP admin sets a victim's address) | Never link by address; a taken address is refused | `an_existing_account_is_never_linked_by_address` |
| I5 | Account enumeration | One message for unknown address, wrong password, disabled and requester accounts | `refused_accounts_get_the_same_answer_...` |
| I6 | Forged callback, replayed state | Social login checks state against the session (`403`) | `a_callback_without_a_started_login_is_refused` |
| I7 | A disabled account keeps its session | Middleware signs it out on the next request | `an_account_disabled_while_signed_in_is_signed_out` |
| I8 | Secrets in env, logs or props | Client secret via `NAME_FILE` allow-list (#113); `Password` type keeps passwords out of logs; password, token and kind fields are `serde(skip)` | `pages_share_only_the_safe_fields_...` |
| I9 | Plain-HTTP or half-configured IdP | Start fails | `a_plain_http_provider_stops_the_start` |
| I10 | Local accounts left on in production | Default off; [U] no guard that refuses `true` with `APP_ENV=production` yet | - |
| I11 | Lock-out of a person by failing on their address (address limit 20/h) | Accepted for local accounts (test and demo only); OIDC users are not affected | - |
| I12 | Client IP behind a reverse proxy is the proxy's | Throttles fall back to per-proxy counting until trusted proxies are set; [U] set with the compose/Helm reverse proxy (#110) | - |
| I13 | Two parallel first sign-ins of one subject | Unique `(provider, provider_id)` and `email`; the second fails with an error, no duplicate | - |

# Zone V3

The V3 zone uses the same sign-in. Its IP range check and its second factor
once per session belong to #16; they need a middleware and a session flag,
which this design leaves room for (no remember-me cookie).

# Open

* [U] Who grants `staff` to an IdP account: an admin page or the roles
  slice; until then `user:create` or the database.
* Login texts move into the shell's i18n module (#15) once both are on main.
