use std::path::PathBuf;

use crate::identity::account::{AccountKind, normalize_email};
use laravel::console::{Console, command};
use laravel::model::create;

/// The shortest password `user:create` and `load:accounts` accept.
pub(crate) const MIN_PASSWORD_CHARS: usize = 12;

use crate::models::User;

/// Create a local account (test and demo environments).
#[command("user:create")]
pub async fn user_create(
    /// The account's email address; also its login.
    email: String,
    /// The account's display name.
    name: String,
    /// staff or stakeholder.
    #[arg(long, default_value = "stakeholder")]
    kind: String,
    /// A file holding the password, such as a Docker secret. Without it the
    /// command asks for the password.
    #[arg(long)]
    password_file: Option<PathBuf>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let email = normalize_email(&email);
    let Some(kind) = AccountKind::parse(&kind).filter(|kind| kind.can_sign_in()) else {
        console.error(format!("`--kind {kind}`: use staff or stakeholder."));
        return Ok(1);
    };
    if User::first_where(User::email.eq(&email)).await?.is_some() {
        console.error(format!("An account for `{email}` exists already."));
        return Ok(1);
    }

    let password = match password_file {
        Some(path) => read_password_file(&path).await?,
        None => console.password("Password").required(true).await?,
    };
    if password.chars().count() < MIN_PASSWORD_CHARS {
        console.error(format!("The password needs at least {MIN_PASSWORD_CHARS} characters."));
        return Ok(1);
    }

    create!(User {
        name: name.trim(),
        email: &email,
        email_verified_at: laravel::now(),
        password: password,
        kind: kind.as_str(),
    })
    .await?;

    console.success(format!("Account `{email}` ({}) created.", kind.as_str()));
    Ok(0)
}

/// The password in `path`, without one trailing line break.
///
/// # Errors
///
/// The file cannot be read.
pub(crate) async fn read_password_file(path: &std::path::Path) -> std::io::Result<String> {
    let content = tokio::fs::read_to_string(path).await?;
    Ok(content
        .strip_suffix("\r\n")
        .or_else(|| content.strip_suffix('\n'))
        .unwrap_or(&content)
        .to_owned())
}
