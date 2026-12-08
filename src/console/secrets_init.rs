use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

use laravel::console::{Console, command};
use ulb_core::secrets::{Database, missing};

fn random32() -> std::io::Result<[u8; 32]> {
    let mut bytes = [0_u8; 32];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes)
}

/// Write the missing secrets of a single-host installation; existing files are kept.
#[command("secrets:init")]
async fn secrets_init(
    console: &mut Console,
    #[arg(long, default_value = "/run/ulb-secrets")] dir: String,
    #[arg(long, default_value = "db")] db_host: String,
    #[arg(long, default_value = "ulb")] db_name: String,
) -> laravel::Result<u8> {
    let dir = Path::new(&dir);
    fs::create_dir_all(dir)?;
    let database = Database {
        host: &db_host,
        name: &db_name,
    };
    let Some(files) = missing(|name| dir.join(name).exists(), &random32()?, &random32()?, &database) else {
        console.error("Only one of db_password and database_url exists; restore the other or remove both and the database volume.");
        return Ok(1);
    };
    for file in &files {
        // 0o444: the PostgreSQL image reads its password file as another user.
        let mut out = OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o444)
            .open(dir.join(file.name))?;
        out.write_all(file.content.as_bytes())?;
        console.line(format!("created {}", file.name));
    }
    Ok(0)
}
