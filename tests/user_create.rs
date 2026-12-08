//! `user:create`: local accounts for test and demo environments (issue #8).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::identity::account::AccountKind;
use app::models::User;
use laravel::testing::prelude::*;

/// A password file in the temp directory, removed when dropped.
struct PasswordFile(PathBuf);

impl PasswordFile {
    fn path(&self) -> &std::path::Path {
        &self.0
    }
}

impl Drop for PasswordFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

/// A valid password, random per call so that none is written in the code.
fn secret() -> String {
    laravel::str::random(20)
}

fn password_file(content: &str) -> PasswordFile {
    static NEXT: AtomicU32 = AtomicU32::new(0);
    let name = format!(
        "ulb-user-create-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    );
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, content).expect("write the password file");
    PasswordFile(path)
}

#[laravel::test]
async fn it_creates_a_staff_account_from_a_password_file(app: Application) -> laravel::Result<()> {
    let secret = secret();
    let file = password_file(&format!("{secret}\n"));
    let path = file.path().to_string_lossy().into_owned();

    app.command_args([
        "user:create",
        " Alex@Example.test ",
        "Alex",
        "--kind",
        "staff",
        "--password-file",
        &path,
    ])
    .await
    .assert_successful();

    let user = User::first_where(User::email.eq("alex@example.test"))
        .await?
        .expect("account created");
    assert_eq!(user.account_kind(), AccountKind::Staff);
    assert!(user.email_verified_at.is_some());
    assert!(laravel::hash::check(&secret, user.password.as_ref().expect("password")).await);

    Ok(())
}

#[laravel::test]
async fn it_creates_stakeholders_by_default(app: Application) -> laravel::Result<()> {
    let file = password_file(&secret());
    let path = file.path().to_string_lossy().into_owned();

    app.command_args(["user:create", "sam@example.test", "Sam", "--password-file", &path])
        .await
        .assert_successful();

    let user = User::first_where(User::email.eq("sam@example.test"))
        .await?
        .expect("account created");
    assert_eq!(user.account_kind(), AccountKind::Stakeholder);

    Ok(())
}

#[laravel::test]
async fn it_refuses_requesters_and_unknown_kinds(app: Application) {
    let file = password_file(&secret());
    let path = file.path().to_string_lossy().into_owned();

    for kind in ["requester", "admin"] {
        app.command_args([
            "user:create",
            "r@example.test",
            "R",
            "--kind",
            kind,
            "--password-file",
            &path,
        ])
        .await
        .assert_exit_code(1);
    }
    app.assert_database_empty("users").await;
}

#[laravel::test]
async fn it_refuses_short_passwords(app: Application) {
    let file = password_file("short\n");
    let path = file.path().to_string_lossy().into_owned();

    app.command_args(["user:create", "s@example.test", "S", "--password-file", &path])
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("at least 12 characters");
    app.assert_database_empty("users").await;
}

#[laravel::test]
async fn it_refuses_an_address_that_has_an_account(app: Application) -> laravel::Result<()> {
    let existing = User::factory().create().await?;
    let file = password_file(&secret());
    let path = file.path().to_string_lossy().into_owned();

    app.command_args(["user:create", &existing.email, "Other", "--password-file", &path])
        .await
        .assert_exit_code(1);
    app.assert_database_count("users", 1).await;

    Ok(())
}

#[laravel::test]
async fn it_asks_for_the_password_without_a_file(app: Application) {
    app.command("user:create p@example.test P")
        .expects_password("Password", secret())
        .await
        .assert_successful();
    app.assert_database_count("users", 1).await;
}
