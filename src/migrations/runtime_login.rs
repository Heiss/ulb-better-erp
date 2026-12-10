//! The application's runtime login (#147, `okf/ops/database-roles.md`): a
//! login role that is a member of `ulb_runtime` and nothing else, so the
//! server and the worker cannot alter or drop what the migrating account
//! owns. Created or renewed by the migrating account after the migrations
//! (`migrate:safe --runtime-login`), or by an operator with
//! `db:runtime-login`.

use laravel::console::{Console, command};
use laravel::db;

/// Whether `login` is a plain role name: a lower-case letter or `_`, then
/// up to 62 lower-case letters, digits or `_`, and not a reserved prefix.
#[must_use]
pub fn is_login_name(login: &str) -> bool {
    let mut bytes = login.bytes();
    bytes
        .next()
        .is_some_and(|first| first.is_ascii_lowercase() || first == b'_')
        && login.len() <= 63
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        && !login.starts_with("pg_")
        && !matches!(login, "ulb_runtime" | "ulb_maintenance" | "postgres")
}

/// Reads the password file: its content without one trailing line break;
/// at least 32 characters, no white space or control characters.
///
/// # Errors
///
/// When the file cannot be read or the password is refused.
pub fn read_password(path: &str) -> Result<String, String> {
    let content = std::fs::read_to_string(path).map_err(|error| format!("cannot read `{path}`: {error}"))?;
    let password = content
        .strip_suffix("\r\n")
        .or_else(|| content.strip_suffix('\n'))
        .unwrap_or(&content);
    if password.len() >= 32 && password.chars().all(|c| c.is_ascii_graphic()) {
        Ok(password.to_owned())
    } else {
        Err(format!(
            "`{path}` holds no password of at least 32 printable characters"
        ))
    }
}

/// Creates `login` (or renews its password) as a login of `ulb_runtime`
/// only: no superuser, no role or database creation, no replication, and
/// no other role. Needs an account that may create roles.
///
/// # Errors
///
/// `422` for a refused name; a database error, such as a missing
/// `ulb_runtime` or no right to create roles.
pub async fn ensure(login: &str, password: &str) -> laravel::Result<()> {
    if !is_login_name(login) {
        return Err(laravel::abort_with(422, format!("`{login}` is no plain role name")));
    }
    db::transaction(async |tx| {
        // Utility statements take no parameters: name and password reach
        // `format(%I, %L)` through transaction-local settings.
        db::query!(tx, "SELECT set_config('ulb.runtime_login', {login}, true), set_config('ulb.runtime_password', {password}, true)")
            .statement()
            .await?;
        db::query!(
            tx,
            "DO $$
             DECLARE
               login text := current_setting('ulb.runtime_login');
               secret text := current_setting('ulb.runtime_password');
               other text;
             BEGIN
               IF NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = 'ulb_runtime') THEN
                 RAISE EXCEPTION 'role ulb_runtime is missing: run the migrations first';
               END IF;
               IF EXISTS (SELECT 1 FROM pg_roles WHERE rolname = login) THEN
                 EXECUTE format('ALTER ROLE %I WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS INHERIT PASSWORD %L', login, secret);
               ELSE
                 EXECUTE format('CREATE ROLE %I WITH LOGIN NOSUPERUSER NOCREATEDB NOCREATEROLE NOREPLICATION NOBYPASSRLS INHERIT PASSWORD %L', login, secret);
               END IF;
               FOR other IN SELECT r.rolname FROM pg_auth_members m JOIN pg_roles r ON r.oid = m.roleid
                            JOIN pg_roles l ON l.oid = m.member WHERE l.rolname = login AND r.rolname <> 'ulb_runtime'
               LOOP
                 EXECUTE format('REVOKE %I FROM %I', other, login);
               END LOOP;
               EXECUTE format('GRANT ulb_runtime TO %I', login);
               IF EXISTS (SELECT 1 FROM pg_class c JOIN pg_roles r ON r.oid = c.relowner WHERE r.rolname = login) THEN
                 RAISE EXCEPTION 'the runtime login % owns database objects; it must own nothing', login;
               END IF;
             END $$"
        )
        .statement()
        .await?;
        Ok(())
    })
    .await
}

/// Create or renew the application's runtime login (a member of
/// `ulb_runtime` only), with the password from a file.
#[command("db:runtime-login")]
pub async fn db_runtime_login(
    /// The login's role name, such as `ulb_app`.
    login: String,
    /// File holding the password, such as `/run/ulb-secrets/runtime_db_password`.
    #[arg(long)]
    password_file: String,
    console: &mut Console,
) -> laravel::Result<u8> {
    match read_password(&password_file) {
        Ok(password) => Ok(create(&login, &password, console).await),
        Err(problem) => {
            console.error(problem);
            Ok(1)
        }
    }
}

/// The pair `--runtime-login` and `--runtime-password-file` of `migrate:safe`:
/// both or neither; the password is read from the file.
pub fn pair(login: Option<String>, password_file: Option<String>) -> Result<Option<(String, String)>, String> {
    match (login, password_file) {
        (None, None) => Ok(None),
        (Some(login), Some(file)) => read_password(&file).map(|password| Some((login, password))),
        _ => Err("--runtime-login and --runtime-password-file go together".into()),
    }
}

/// Create or renew the login and report it on the console; the exit code.
pub async fn create(login: &str, password: &str, console: &mut Console) -> u8 {
    match ensure(login, password).await {
        Ok(()) => {
            console.success(format!("Runtime login `{login}` is a member of ulb_runtime only."));
            0
        }
        Err(error) => {
            console.error(format!("runtime login: {error}"));
            1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{is_login_name, pair, read_password};

    #[test]
    fn a_login_is_a_plain_role_name() {
        for good in ["ulb_app", "_x", "a1", &"a".repeat(63)] {
            assert!(is_login_name(good), "{good}");
        }
        for bad in [
            "",
            "1abc",
            "Ulb",
            "ulb-app",
            "ulb app",
            "x\"y",
            &"a".repeat(64),
            "pg_x",
            "ulb_runtime",
            "ulb_maintenance",
            "postgres",
        ] {
            assert!(!is_login_name(bad), "{bad}");
        }
    }

    #[test]
    fn the_password_file_holds_one_long_printable_password() {
        let file = |name: &str, content: &str| {
            let path = std::env::temp_dir().join(format!("ulb-runtime-pw-{}-{name}", std::process::id()));
            std::fs::write(&path, content).expect("write");
            path.to_string_lossy().into_owned()
        };
        let sample = "0123456789abcdef".repeat(2);
        let password = sample.as_str();
        assert_eq!(read_password(&file("plain", password)), Ok(password.into()));
        assert_eq!(
            read_password(&file("lf", &format!("{password}\n"))),
            Ok(password.into())
        );
        assert!(read_password(&file("short", "abc")).is_err());
        assert!(read_password(&file("space", &format!("{password} x"))).is_err());
        assert!(read_password("/nonexistent/ulb-pw").is_err_and(|problem| problem.contains("cannot read")));
    }

    #[test]
    fn the_runtime_options_of_migrate_safe_go_together() {
        assert_eq!(pair(None, None), Ok(None));
        let together = "--runtime-login and --runtime-password-file go together";
        assert_eq!(pair(Some("ulb_app".into()), None), Err(together.into()));
        assert_eq!(pair(None, Some("/run/pw".into())), Err(together.into()));
        let missing = pair(Some("ulb_app".into()), Some("/nonexistent/ulb-pw".into()));
        assert!(missing.unwrap_err().contains("cannot read"));
    }
}
