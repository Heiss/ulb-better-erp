//! Live delivery (#277, Q14 [E]): the app publishes broadcasts to a
//! self-hosted Pusher-compatible server that scales over Redis. Compose
//! runs it as the service `live`; the proxy hands it the browser's
//! WebSocket path `/app/…`, so the browser connects to the page's own
//! origin and needs only the public key, given at run time (the image is
//! built once for every installation).

use laravel::config::broadcasting::ConnectionConfig;
use serde_json::{Value, json};

/// The private channel `live:check` publishes on, without `private-`.
pub const CHECK_CHANNEL: &str = "live-check";

/// The event `live:check` publishes.
pub const CHECK_EVENT: &str = "live.check";

/// What the browser needs to connect: `{ "key": … }` when broadcasts go to
/// a live server with a key, else `None` and the chat reloads on a timer.
#[must_use]
pub fn browser(config: &laravel::config::Config) -> Option<Value> {
    let broadcasting = &config.broadcasting;
    match broadcasting.connection(&broadcasting.default) {
        Ok(ConnectionConfig::Reverb(server)) if !server.key.is_empty() => Some(json!({ "key": server.key })),
        _ => None,
    }
}
