//! Live delivery (#277): the browser gets the live server's key at run time,
//! and `live:check` publishes through the configured connection.

use std::sync::OnceLock;

use app::models::User;
use laravel::broadcast;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

/// Key and secret built at run time, so no literal looks like a credential.
fn credentials() -> &'static (String, String) {
    static CREDENTIALS: OnceLock<(String, String)> = OnceLock::new();
    CREDENTIALS.get_or_init(|| {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.subsec_nanos());
        let seed = format!("{:x}{nanos:x}", std::process::id());
        (format!("k{seed}"), format!("s{seed}{seed}"))
    })
}

/// A live server that nobody runs: port 9 (discard) on the loopback.
fn with_live_server() -> Application {
    let (key, secret) = credentials();
    app::testing::configure()
        .with_env("BROADCAST_CONNECTION", "reverb")
        .with_env("REVERB_APP_ID", "ulb")
        .with_env("REVERB_APP_KEY", key)
        .with_env("REVERB_APP_SECRET", secret)
        .with_env("REVERB_HOST", "127.0.0.1")
        .with_env("REVERB_PORT", "9")
        .create()
}

#[laravel::test(app = with_live_server)]
async fn pages_give_the_browser_the_live_key(app: Application) {
    let user = User::factory().create().await.unwrap();
    app.get("/")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("live", json!({ "key": credentials().0 }));
    // Guests too: the key is public, the channels are not.
    app.get("/login")
        .await
        .assert_inertia()
        .equals("live", json!({ "key": credentials().0 }));
}

#[laravel::test]
async fn without_a_live_server_the_browser_gets_no_key(app: Application) {
    app.get("/login").await.assert_inertia().equals("live", Value::Null);
}

#[laravel::test]
async fn live_check_publishes_on_its_private_channel(app: Application) {
    let broadcasts = broadcast::fake();
    app.command_args(["live:check"])
        .await
        .assert_successful()
        .assert_output_contains("published live.check on private-live-check");
    let records = broadcasts.broadcast_named(app::config::live::CHECK_EVENT);
    assert_eq!(records.len(), 1);
    assert_eq!(
        records[0].channels,
        [format!("private-{}", app::config::live::CHECK_CHANNEL)]
    );
}

#[laravel::test(app = with_live_server)]
async fn live_check_fails_when_the_server_is_unreachable(app: Application) {
    app.command_args(["live:check"])
        .await
        .assert_failed()
        .assert_error_output_contains("live server not reached");
}
