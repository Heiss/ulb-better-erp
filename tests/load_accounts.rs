//! `load:accounts`: the accounts of the load test (issue #184,
//! okf/ops/load-test.md).

use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};

use app::identity::account::AccountKind;
use app::models::User;
use app::org::{OrgUnit, OrgUnitKind, OrgUnitMember};
use app::roles::RoleAssignment;
use laravel::model::create;
use laravel::testing::prelude::*;

/// A password file in the temp directory, removed when dropped.
struct PasswordFile(PathBuf);

impl PasswordFile {
    fn new(content: &str) -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "ulb-load-accounts-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        std::fs::write(&path, content).expect("write the password file");
        Self(path)
    }

    fn arg(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
}

impl Drop for PasswordFile {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

async fn account(email: &str) -> laravel::Result<User> {
    Ok(User::first_where(User::email.eq(email)).await?.expect("account exists"))
}

#[laravel::test]
async fn it_creates_staff_accounts_that_share_one_password(app: Application) -> laravel::Result<()> {
    let secret = laravel::str::random(20);
    let file = PasswordFile::new(&format!("{secret}\n"));

    app.command_args([
        "load:accounts",
        "3",
        "--prefix",
        "ci-load",
        "--password-file",
        &file.arg(),
    ])
    .await
    .assert_successful()
    .assert_error_output_contains("3 created");

    app.assert_database_count("users", 3).await;
    for n in 1..=3 {
        let user = account(&format!("ci-load-{n}@example.test")).await?;
        assert_eq!(user.account_kind(), AccountKind::Staff);
        assert!(user.email_verified_at.is_some());
        let hash = user.password.as_ref().expect("password");
        assert!(
            laravel::hash::check(&secret, hash).await,
            "account {n} signs in with the password"
        );
    }

    Ok(())
}

#[laravel::test]
async fn a_second_run_renews_the_password_and_adds_none_twice(app: Application) -> laravel::Result<()> {
    let first = PasswordFile::new(&laravel::str::random(20));
    app.command_args(["load:accounts", "2", "--password-file", &first.arg()])
        .await
        .assert_successful();

    let secret = laravel::str::random(20);
    let second = PasswordFile::new(&secret);
    app.command_args(["load:accounts", "2", "--password-file", &second.arg()])
        .await
        .assert_successful()
        .assert_error_output_contains("0 created, 2 with a new password");

    app.assert_database_count("users", 2).await;
    let user = account("load-2@example.test").await?;
    assert!(laravel::hash::check(&secret, user.password.as_ref().expect("password")).await);

    Ok(())
}

#[laravel::test]
async fn with_a_team_every_account_leads_it(app: Application) -> laravel::Result<()> {
    let kind = create!(OrgUnitKind {
        key: "team",
        label: "Team",
        isolated: false,
        owns_services: true
    })
    .await?;
    let team = create!(OrgUnit {
        parent_id: None,
        kind_id: kind.id,
        name: "Lasttest"
    })
    .await?;
    let file = PasswordFile::new(&laravel::str::random(20));

    for _ in 0..2 {
        app.command_args([
            "load:accounts",
            "2",
            "--team",
            "Lasttest",
            "--password-file",
            &file.arg(),
        ])
        .await
        .assert_successful();
    }

    app.assert_database_count("org_unit_members", 2).await;
    for n in 1..=2 {
        let user = account(&format!("load-{n}@example.test")).await?;
        let member = OrgUnitMember::query()
            .filter(OrgUnitMember::org_unit_id.eq(team.id) & OrgUnitMember::user_id.eq(user.id))
            .first()
            .await?;
        assert!(member.is_some(), "account {n} is a member");
        let roles = RoleAssignment::query()
            .filter(RoleAssignment::user_id.eq(user.id))
            .get()
            .await?;
        assert_eq!(roles.len(), 1, "account {n} holds the role Leitung once");
    }

    Ok(())
}

#[laravel::test]
async fn it_refuses_bad_input_and_writes_nothing(app: Application) {
    let good = PasswordFile::new(&laravel::str::random(20));
    let short = PasswordFile::new("short\n");

    let (good, short) = (good.arg(), short.arg());
    for (args, message) in [
        (vec!["0", "--password-file", &good], "The count is 1 to 100000"),
        (vec!["100001", "--password-file", &good], "The count is 1 to 100000"),
        (vec!["2", "--prefix", "Load_1", "--password-file", &good], "`--prefix`"),
        (vec!["2", "--password-file", &short], "at least 12 characters"),
        (
            vec!["2", "--team", "nobody", "--password-file", &good],
            "no unit named `nobody`",
        ),
    ] {
        let mut all = vec!["load:accounts"];
        all.extend(args);
        app.command_args(all)
            .await
            .assert_exit_code(1)
            .assert_error_output_contains(message);
    }
    app.assert_database_empty("users").await;
}
