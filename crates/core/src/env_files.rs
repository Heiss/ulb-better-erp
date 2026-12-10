//! `NAME_FILE` secrets: a variable `NAME_FILE=/run/secrets/name` gives
//! `NAME` the content of that file. The container image has no shell, so
//! the binary resolves them itself before the application reads its
//! configuration (`okf/ops/docker.md`).

use std::collections::BTreeMap;

/// Suffix that marks a variable whose value is a file path.
pub const FILE_SUFFIX: &str = "_FILE";

/// The settings that may come from a file. Only these: other `*_FILE`
/// variables of the host or base image (`SSL_CERT_FILE`, `PIP_CONFIG_FILE`)
/// are paths for other programs and stay untouched.
pub const SECRET_NAMES: &[&str] = &[
    "APP_KEY",
    "DATABASE_URL",
    "REDIS_URL",
    "OIDC_CLIENT_SECRET",
    "REVERB_APP_KEY",
    "REVERB_APP_SECRET",
    "METRICS_TOKEN",
];

/// Why the secret files cannot be resolved; the start must fail.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum EnvFileError {
    /// `NAME` and `NAME_FILE` are both set.
    #[error("`{0}` and `{0}_FILE` are both set; set only one")]
    Both(String),
    /// The file cannot be read.
    #[error("`{name}_FILE`: cannot read `{path}`: {reason}")]
    Unreadable {
        /// The variable without the suffix.
        name: String,
        /// The path in `NAME_FILE`.
        path: String,
        /// The error of the read.
        reason: String,
    },
}

/// Returns the variables to set: `NAME` with the content of the file named
/// by `NAME_FILE`, without one trailing line break. `read` reads a file.
///
/// # Errors
///
/// Fails when `NAME` and `NAME_FILE` are both set or a file cannot be read.
pub fn resolve<R>(vars: &BTreeMap<String, String>, read: R) -> Result<Vec<(String, String)>, EnvFileError>
where
    R: Fn(&str) -> std::io::Result<String>,
{
    let mut resolved = Vec::new();
    for (key, path) in vars {
        let Some(name) = key.strip_suffix(FILE_SUFFIX).filter(|name| SECRET_NAMES.contains(name)) else {
            continue;
        };
        if vars.contains_key(name) {
            return Err(EnvFileError::Both(name.to_owned()));
        }
        let content = read(path).map_err(|error| EnvFileError::Unreadable {
            name: name.to_owned(),
            path: path.clone(),
            reason: error.to_string(),
        })?;
        let value = content
            .strip_suffix("\r\n")
            .or_else(|| content.strip_suffix('\n'))
            .unwrap_or(&content);
        resolved.push((name.to_owned(), value.to_owned()));
    }
    Ok(resolved)
}

/// The `NAME_FILE` variables a child process of this binary must not
/// inherit: once [`resolve`] has set `NAME`, the child would see both and
/// refuse to start.
#[must_use]
pub fn resolved_file_vars(vars: &BTreeMap<String, String>) -> Vec<String> {
    SECRET_NAMES
        .iter()
        .filter(|name| vars.contains_key(**name))
        .map(|name| format!("{name}{FILE_SUFFIX}"))
        .filter(|key| vars.contains_key(key))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Error, ErrorKind};

    fn vars(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    fn files(path: &str) -> std::io::Result<String> {
        match path {
            "/run/secrets/key" => Ok("base64:abc\n".to_owned()),
            "/run/secrets/crlf" => Ok("pw\r\n".to_owned()),
            "/run/secrets/two" => Ok("a\n\n".to_owned()),
            "/run/secrets/raw" => Ok("raw".to_owned()),
            _ => Err(Error::new(ErrorKind::NotFound, "not found")),
        }
    }

    #[test]
    fn file_content_becomes_the_variable_without_one_line_break() {
        let input = vars(&[
            ("APP_KEY_FILE", "/run/secrets/key"),
            ("DATABASE_URL_FILE", "/run/secrets/crlf"),
            ("REDIS_URL_FILE", "/run/secrets/two"),
            ("OIDC_CLIENT_SECRET_FILE", "/run/secrets/raw"),
            ("OTHER", "x"),
        ]);
        assert_eq!(
            resolve(&input, files),
            Ok(vec![
                ("APP_KEY".to_owned(), "base64:abc".to_owned()),
                ("DATABASE_URL".to_owned(), "pw".to_owned()),
                ("OIDC_CLIENT_SECRET".to_owned(), "raw".to_owned()),
                ("REDIS_URL".to_owned(), "a\n".to_owned()),
            ])
        );
    }

    #[test]
    fn a_file_without_line_break_is_taken_as_is() {
        let input = vars(&[("APP_KEY_FILE", "/run/secrets/raw")]);
        assert_eq!(
            resolve(&input, files),
            Ok(vec![("APP_KEY".to_owned(), "raw".to_owned())])
        );
    }

    #[test]
    fn file_variables_of_other_programs_are_left_alone() {
        // Found 2026-12-08: `PIP_CONFIG_FILE` on a host stopped the start, and
        // the image's own `SSL_CERT_FILE` would have set `SSL_CERT`.
        let input = vars(&[
            ("PIP_CONFIG_FILE", "/nope"),
            ("SSL_CERT_FILE", "/run/secrets/key"),
            ("SSL_CERT", "x"),
        ]);
        assert_eq!(resolve(&input, files), Ok(vec![]));
    }

    #[test]
    fn both_set_fails() {
        let input = vars(&[("APP_KEY", "x"), ("APP_KEY_FILE", "/run/secrets/key")]);
        let error = resolve(&input, files).unwrap_err();
        assert_eq!(error, EnvFileError::Both("APP_KEY".to_owned()));
        assert_eq!(
            error.to_string(),
            "`APP_KEY` and `APP_KEY_FILE` are both set; set only one"
        );
    }

    #[test]
    fn unreadable_file_fails_with_the_path() {
        let input = vars(&[("APP_KEY_FILE", "/nope")]);
        assert_eq!(
            resolve(&input, files).unwrap_err().to_string(),
            "`APP_KEY_FILE`: cannot read `/nope`: not found"
        );
    }

    #[test]
    fn a_bare_suffix_is_not_a_secret() {
        let input = vars(&[("_FILE", "/run/secrets/key")]);
        assert_eq!(resolve(&input, files), Ok(vec![]));
    }

    #[test]
    fn a_child_drops_the_file_variables_already_resolved() {
        let env = vars(&[
            ("APP_KEY", "base64:abc"),
            ("APP_KEY_FILE", "/run/secrets/key"),
            ("REDIS_URL_FILE", "/run/secrets/redis"),
            ("SSL_CERT_FILE", "/etc/ssl/cert.pem"),
            ("SSL_CERT", "x"),
        ]);
        assert_eq!(resolved_file_vars(&env), vec!["APP_KEY_FILE".to_owned()]);
        assert_eq!(resolved_file_vars(&vars(&[("APP_KEY", "k")])), Vec::<String>::new());
    }
}
