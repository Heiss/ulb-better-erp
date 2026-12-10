//! `ulb secrets:init`: the secrets of a fresh single-host installation,
//! written once into a volume that Compose mounts read-only into the other
//! services. Existing files are never overwritten (`okf/ops/docker.md`).

/// One secret file to write.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SecretFile {
    /// File name inside the secrets directory.
    pub name: &'static str,
    /// Content, without a trailing line break.
    pub content: String,
}

/// Where the application reaches its database.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Database<'a> {
    /// Host name, e.g. the Compose service `db`.
    pub host: &'a str,
    /// Database and user name.
    pub name: &'a str,
}

const HEX: &[u8; 16] = b"0123456789abcdef";
const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn hex(bytes: &[u8]) -> String {
    bytes
        .iter()
        .flat_map(|byte| [HEX[usize::from(byte >> 4)], HEX[usize::from(byte & 0xf)]])
        .map(char::from)
        .collect()
}

/// Standard base64 with padding.
#[must_use]
pub fn base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let triple = chunk
            .iter()
            .enumerate()
            .fold(0_u32, |acc, (index, byte)| acc | u32::from(*byte) << (16 - 8 * index));
        for index in 0..4 {
            if index <= chunk.len() {
                let sextet = (triple >> (18 - 6 * index)) & 0x3f;
                out.push(char::from(BASE64[sextet as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

/// The files that are missing: the application key, the database password
/// and the database URL built from it. `exists` says whether a file is
/// already there; `key` and `password` are 32 random bytes each.
///
/// When only one of the password file and the URL file exists, `None` is
/// returned: the installation is inconsistent and needs a person, because
/// a new password would not match the initialised database.
#[must_use]
pub fn missing(
    exists: impl Fn(&str) -> bool,
    key: &[u8; 32],
    password: &[u8; 32],
    database: &Database<'_>,
) -> Option<Vec<SecretFile>> {
    let mut files = Vec::new();
    if !exists("app_key") {
        files.push(SecretFile {
            name: "app_key",
            content: format!("base64:{}", base64(key)),
        });
    }
    match (exists("db_password"), exists("database_url")) {
        (true, true) => {}
        (true, false) | (false, true) => return None,
        (false, false) => {
            let password = hex(password);
            let Database { host, name } = database;
            files.push(SecretFile {
                name: "database_url",
                content: format!("postgres://{name}:{password}@{host}:5432/{name}"),
            });
            files.push(SecretFile {
                name: "db_password",
                content: password,
            });
        }
    }
    Some(files)
}

/// The runtime login of the application (#147): `<name>_app`, a member of
/// the NOLOGIN role `ulb_runtime` that owns nothing. `db:runtime-login`
/// creates it from these files after the migrations.
#[must_use]
pub fn runtime_login(database: &Database<'_>) -> String {
    format!("{}_app", database.name)
}

/// The missing files of the runtime login: its password and the URL the
/// application and the worker connect with. `None` when only one of the
/// two exists, as for the migrating account's pair.
#[must_use]
pub fn missing_runtime(
    exists: impl Fn(&str) -> bool,
    password: &[u8; 32],
    database: &Database<'_>,
) -> Option<Vec<SecretFile>> {
    match (exists("runtime_db_password"), exists("runtime_database_url")) {
        (true, true) => Some(Vec::new()),
        (true, false) | (false, true) => None,
        (false, false) => {
            let password = hex(password);
            let login = runtime_login(database);
            let Database { host, name } = database;
            Some(vec![
                SecretFile {
                    name: "runtime_database_url",
                    content: format!("postgres://{login}:{password}@{host}:5432/{name}"),
                },
                SecretFile {
                    name: "runtime_db_password",
                    content: password,
                },
            ])
        }
    }
}

/// The live server's application id (#277), the same in the app and the
/// server; not a secret.
pub const LIVE_APP_ID: &str = "ulb";

/// The missing files of the live server (#277): the key and secret the app
/// and the Pusher-compatible server share, and the password of Redis,
/// through which the server scales. Each stands alone: a file written anew
/// counts for both sides at their next start; Redis holds no data to keep.
#[must_use]
pub fn missing_live(exists: impl Fn(&str) -> bool, random: [&[u8; 32]; 3]) -> Vec<SecretFile> {
    let [key, secret, password] = random;
    [
        // The key is public (browsers send it); 16 bytes are enough to name the app.
        ("live_app_key", hex(&key[..16])),
        ("live_app_secret", hex(secret)),
        ("redis_password", hex(password)),
    ]
    .into_iter()
    .filter(|(name, _)| !exists(name))
    .map(|(name, content)| SecretFile { name, content })
    .collect()
}

/// Every file [`write_missing`] writes into a fresh directory, in order.
/// `cargo xtask compose-secrets` checks that Compose reads no other file
/// from the secrets volume.
pub const FILES: &[&str] = &[
    "app_key",
    "database_url",
    "db_password",
    "runtime_database_url",
    "runtime_db_password",
    "live_app_key",
    "live_app_secret",
    "redis_password",
];

/// 32 bytes from the kernel's random source.
///
/// # Errors
///
/// Fails when `/dev/urandom` cannot be read.
pub fn random32() -> std::io::Result<[u8; 32]> {
    use std::io::Read;
    // Read into a Vec: a zero-filled array as buffer reads as a hard-coded
    // key to CodeQL (rust/hard-coded-cryptographic-value).
    let mut bytes = Vec::with_capacity(32);
    std::fs::File::open("/dev/urandom")?.take(32).read_to_end(&mut bytes)?;
    bytes
        .try_into()
        .map_err(|_| std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "short read from /dev/urandom"))
}

/// Why `secrets:init` wrote nothing or stopped.
#[derive(Debug, thiserror::Error)]
pub enum InitError {
    /// Only one of `db_password` and `database_url` exists, or of
    /// `runtime_db_password` and `runtime_database_url`.
    #[error(
        "only one of db_password and database_url (or of runtime_db_password and runtime_database_url) exists; restore the other or remove both and the database volume"
    )]
    HalfDatabase,
    /// Reading random bytes or writing a file failed.
    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Writes the missing secret files into `dir` (created if needed) with
/// mode 0444 and returns their names. Existing files are never touched;
/// a file that appears meanwhile makes the write fail, not overwrite.
///
/// # Errors
///
/// See [`InitError`].
pub fn write_missing(
    dir: &std::path::Path,
    random: impl Fn() -> std::io::Result<[u8; 32]>,
    database: &Database<'_>,
) -> Result<Vec<&'static str>, InitError> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::create_dir_all(dir)?;
    let mut files =
        missing(|name| dir.join(name).exists(), &random()?, &random()?, database).ok_or(InitError::HalfDatabase)?;
    files.extend(missing_runtime(|name| dir.join(name).exists(), &random()?, database).ok_or(InitError::HalfDatabase)?);
    files.extend(missing_live(
        |name| dir.join(name).exists(),
        [&random()?, &random()?, &random()?],
    ));
    let mut written = Vec::new();
    for file in files {
        // 0o444: the PostgreSQL image reads its password file as another user.
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o444)
            .open(dir.join(file.name))?
            .write_all(file.content.as_bytes())?;
        written.push(file.name);
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    fn fresh_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ulb-secrets-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    #[test]
    fn random_bytes_differ_between_calls() {
        let (first, second) = (random32().unwrap(), random32().unwrap());
        assert_ne!(first, second);
        assert_ne!(first, [0; 32]);
        assert_ne!(first, [1; 32]);
    }

    #[test]
    fn write_missing_creates_read_only_files_once() {
        let dir = fresh_dir("once");
        let written = write_missing(&dir, || Ok([7; 32]), &DB).unwrap();
        assert_eq!(written, FILES);
        let key = std::fs::read_to_string(dir.join("app_key")).unwrap();
        assert_eq!(key, format!("base64:{}", base64(&[7; 32])));
        let mode = std::fs::metadata(dir.join("db_password")).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o444);
        let again = write_missing(&dir, || Ok([9; 32]), &DB).unwrap();
        assert_eq!(again, Vec::<&str>::new());
        assert_eq!(std::fs::read_to_string(dir.join("app_key")).unwrap(), key);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn write_missing_refuses_half_a_database_secret() {
        let dir = fresh_dir("half");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("db_password"), "x").unwrap();
        let error = write_missing(&dir, || Ok([7; 32]), &DB).unwrap_err();
        assert!(matches!(error, InitError::HalfDatabase), "{error}");
        assert!(!dir.join("app_key").exists());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_runtime_login_gets_its_own_password_and_url() {
        let password = random32().unwrap();
        let files = missing_runtime(|_| false, &password, &DB).unwrap();
        let hex = hex(&password);
        assert_eq!(
            files,
            vec![
                SecretFile {
                    name: "runtime_database_url",
                    content: format!("postgres://ulb_app:{hex}@db:5432/ulb")
                },
                SecretFile {
                    name: "runtime_db_password",
                    content: hex
                },
            ]
        );
        assert_eq!(runtime_login(&DB), "ulb_app");
        assert_eq!(missing_runtime(|_| true, &password, &DB), Some(Vec::new()));
        assert_eq!(
            missing_runtime(|name| name == "runtime_db_password", &password, &DB),
            None
        );
        assert_eq!(
            missing_runtime(|name| name == "runtime_database_url", &password, &DB),
            None
        );
    }

    #[test]
    fn an_existing_installation_gets_only_the_runtime_files() {
        // Installed before #147: key and owner pair exist, the runtime pair is added.
        let dir = fresh_dir("upgrade");
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["app_key", "database_url", "db_password"] {
            std::fs::write(dir.join(name), "kept").unwrap();
        }
        let written = write_missing(&dir, random32, &DB).unwrap();
        assert_eq!(
            written,
            vec![
                "runtime_database_url",
                "runtime_db_password",
                "live_app_key",
                "live_app_secret",
                "redis_password"
            ]
        );
        assert_eq!(std::fs::read_to_string(dir.join("db_password")).unwrap(), "kept");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn the_live_server_gets_its_key_secret_and_redis_password() {
        let (key, secret, password) = (random32().unwrap(), random32().unwrap(), random32().unwrap());
        let files = missing_live(|_| false, [&key, &secret, &password]);
        let names: Vec<&str> = files.iter().map(|file| file.name).collect();
        assert_eq!(names, ["live_app_key", "live_app_secret", "redis_password"]);
        assert_eq!(files[0].content, hex(&key[..16]), "the public key is half as long");
        assert_eq!(files[1].content, hex(&secret));
        assert_eq!(files[2].content, hex(&password));
        // Each stands alone: only the missing one is written.
        let only = missing_live(|name| name != "redis_password", [&key, &secret, &password]);
        assert_eq!(
            only.iter().map(|file| file.name).collect::<Vec<_>>(),
            ["redis_password"]
        );
        assert_eq!(missing_live(|_| true, [&key, &secret, &password]), Vec::new());
    }

    #[test]
    fn write_missing_passes_a_random_failure_on() {
        let dir = fresh_dir("fail");
        let error = write_missing(&dir, || Err(std::io::Error::other("no entropy")), &DB).unwrap_err();
        assert_eq!(error.to_string(), "no entropy");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    const DB: Database<'static> = Database {
        host: "db",
        name: "ulb",
    };

    #[test]
    fn base64_matches_the_rfc_vectors() {
        let vectors = [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ];
        for (plain, encoded) in vectors {
            assert_eq!(base64(plain.as_bytes()), encoded, "{plain}");
        }
        assert_eq!(base64(&[0xff, 0xef, 0x3e]), "/+8+");
    }

    #[test]
    fn hex_is_lower_case_and_two_digits_per_byte() {
        assert_eq!(hex(&[0x00, 0x0f, 0xa5, 0xff]), "000fa5ff");
    }

    // Random inputs, not literals: the tests must not hold fixed key material
    // (CodeQL rust/hard-coded-cryptographic-value).
    fn two_random() -> ([u8; 32], [u8; 32]) {
        (random32().unwrap(), random32().unwrap())
    }

    #[test]
    fn fresh_directory_gets_every_file() {
        let (key, password) = two_random();
        let files = missing(|_| false, &key, &password, &DB).unwrap();
        let password = hex(&password);
        assert_eq!(password.len(), 64);
        assert_eq!(
            files,
            vec![
                SecretFile {
                    name: "app_key",
                    content: format!("base64:{}", base64(&key))
                },
                SecretFile {
                    name: "database_url",
                    content: format!("postgres://ulb:{password}@db:5432/ulb")
                },
                SecretFile {
                    name: "db_password",
                    content: password
                },
            ]
        );
    }

    #[test]
    fn existing_files_are_kept() {
        let (key, password) = two_random();
        assert_eq!(missing(|_| true, &key, &password, &DB), Some(vec![]));
        let only_key = missing(|name| name != "app_key", &key, &password, &DB).unwrap();
        assert_eq!(only_key.len(), 1);
        assert_eq!(only_key[0].name, "app_key");
    }

    #[test]
    fn half_a_database_secret_needs_a_person() {
        let (key, password) = two_random();
        assert_eq!(missing(|name| name == "db_password", &key, &password, &DB), None);
        assert_eq!(missing(|name| name == "database_url", &key, &password, &DB), None);
    }
}
