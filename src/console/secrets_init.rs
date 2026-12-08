use std::path::Path;

use laravel::console::{Console, command};
use ulb_core::secrets::{Database, random32, write_missing};

/// Write the missing secrets of a single-host installation; existing files are kept.
#[command("secrets:init")]
async fn secrets_init(
    console: &mut Console,
    #[arg(long, default_value = "/run/ulb-secrets")] dir: String,
    #[arg(long, default_value = "db")] db_host: String,
    #[arg(long, default_value = "ulb")] db_name: String,
) -> u8 {
    let database = Database {
        host: &db_host,
        name: &db_name,
    };
    match write_missing(Path::new(&dir), random32, &database) {
        Ok(written) => {
            for name in written {
                console.line(format!("created {name}"));
            }
            0
        }
        Err(error) => {
            console.error(error.to_string());
            1
        }
    }
}
