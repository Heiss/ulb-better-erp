//! The live server as the web client reaches it (`REVERB_*`, the same
//! values the client is built with as `VITE_REVERB_*`). The strict
//! Content-Security-Policy allows a socket to exactly this origin (#272).

use crate::http::csp::{LiveOriginError, live_origin};
use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct LiveServer {
    /// Empty: the client opens no socket.
    #[env("REVERB_APP_KEY")]
    pub key: Option<String>,
    #[env("REVERB_SCHEME", default = "http")]
    pub scheme: String,
    #[env("REVERB_HOST", default = "localhost")]
    pub host: String,
    #[env("REVERB_PORT", default = 8080)]
    pub port: u16,
}

impl LiveServer {
    /// The origin for `connect-src`, `None` without an app key.
    ///
    /// # Errors
    ///
    /// A scheme or host that cannot go into the policy; the start stops on it.
    pub fn origin(&self) -> Result<Option<String>, LiveOriginError> {
        live_origin(
            self.key.as_deref().unwrap_or_default(),
            &self.scheme,
            &self.host,
            self.port,
        )
    }
}
