use std::time::Duration;

use laravel::console::{Console, command};

/// Ask the running server for `/up`; exit 0 when it answers 200 (container health check).
#[command("healthcheck")]
async fn healthcheck(console: &mut Console) -> u8 {
    let host = std::env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
    let port = std::env::var("SERVER_PORT").unwrap_or_else(|_| "8000".to_owned());
    let result =
        ulb_core::health::target(&host, &port).and_then(|addr| ulb_core::health::probe(addr, Duration::from_secs(3)));
    match result {
        Ok(()) => 0,
        Err(error) => {
            console.error(error);
            1
        }
    }
}
