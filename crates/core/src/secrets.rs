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

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn fresh_directory_gets_every_file() {
        let files = missing(|_| false, &[0; 32], &[0xab; 32], &DB).unwrap();
        let password = "ab".repeat(32);
        assert_eq!(
            files,
            vec![
                SecretFile {
                    name: "app_key",
                    content: format!("base64:{}", "A".repeat(43) + "=")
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
        assert_eq!(missing(|_| true, &[1; 32], &[2; 32], &DB), Some(vec![]));
        let only_key = missing(|name| name != "app_key", &[0; 32], &[0; 32], &DB).unwrap();
        assert_eq!(only_key.len(), 1);
        assert_eq!(only_key[0].name, "app_key");
    }

    #[test]
    fn half_a_database_secret_needs_a_person() {
        assert_eq!(missing(|name| name == "db_password", &[0; 32], &[0; 32], &DB), None);
        assert_eq!(missing(|name| name == "database_url", &[0; 32], &[0; 32], &DB), None);
    }
}
