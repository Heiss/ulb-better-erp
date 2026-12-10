use laravel::broadcast;
use laravel::console::{Console, command};
use serde_json::json;

use crate::config::live::{CHECK_CHANNEL, CHECK_EVENT};

/// Publish one test event on the private channel `live-check` now, through
/// the configured broadcast connection; a subscribed client sees whether
/// the app reaches the live server (#277, `okf/ops/docker.md`).
#[command("live:check")]
async fn live_check(console: &mut Console) -> u8 {
    let sent = broadcast::private(CHECK_CHANNEL)
        .send_now(CHECK_EVENT, json!({ "at": laravel::now().to_string() }))
        .await;
    match sent {
        Ok(()) => {
            console.line(format!("published {CHECK_EVENT} on private-{CHECK_CHANNEL}"));
            0
        }
        Err(error) => {
            console.error(format!("live server not reached: {error}"));
            1
        }
    }
}
