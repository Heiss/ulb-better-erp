//! Trusted proxies in zone V3 (#160, Z11 in
//! okf/architecture/zones-network.md): the network filter sees the client
//! the proxy reports only when the peer is exactly a proxy of
//! `TRUSTED_PROXIES`. Only the V3 build compiles these tests:
//! `cargo test --features zone-v3 --test proxies_v3`.
#![cfg(feature = "zone-v3")]

use laravel::testing::prelude::*;

const OUTSIDE: [u8; 4] = [203, 0, 113, 7];

/// The proxy of these tests; outside the allowed networks, as required.
const PROXY: [u8; 4] = [10, 9, 0, 2];

fn behind_the_proxy() -> Application {
    app::testing::configure()
        .with_env("TRUSTED_PROXIES", "10.9.0.2")
        .create()
}

#[laravel::test(app = behind_the_proxy)]
async fn a_forged_header_from_outside_does_not_open_the_networks(app: Application) {
    for forged in ["127.0.0.1", "127.0.0.1, 10.9.0.2", "::1"] {
        app.get("/login")
            .with_ip(OUTSIDE)
            .header("x-forwarded-for", forged)
            .await
            .assert_forbidden();
    }
}

#[laravel::test(app = behind_the_proxy)]
async fn behind_the_proxy_the_client_the_proxy_saw_counts(app: Application) {
    app.get("/login")
        .with_ip(PROXY)
        .header("x-forwarded-for", "127.0.0.1")
        .await
        .assert_ok();
    app.get("/login")
        .with_ip(PROXY)
        .header("x-forwarded-for", "203.0.113.7")
        .await
        .assert_forbidden();
    // The client controls only the entries before the one the proxy adds.
    app.get("/login")
        .with_ip(PROXY)
        .header("x-forwarded-for", "127.0.0.1, 203.0.113.7")
        .await
        .assert_forbidden();
}

#[laravel::test(app = behind_the_proxy)]
async fn a_request_without_the_header_counts_as_the_proxy_and_is_refused(app: Application) {
    app.get("/login").with_ip(PROXY).await.assert_forbidden();
}

#[test]
#[should_panic(expected = "the proxy `127.0.0.1` lies in `ZONE_V3_ALLOWED_IPS`")]
fn a_proxy_inside_the_networks_stops_the_start() {
    let _app = app::testing::configure()
        .with_env("TRUSTED_PROXIES", "127.0.0.1")
        .create();
}
