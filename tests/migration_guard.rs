//! The migration guard (#176, MIG-06): a database that recorded a migration
//! this binary does not know is refused. The lock of `migrate:safe` is run
//! twice at once in the CI job "E2E (Playwright)", start step.

use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_database_of_this_version_passes(_app: Application) {
    assert!(app::migrations::start_check().await.is_ok());
    let recorded = app::migrations::recorded().await.unwrap();
    assert!(
        recorded.iter().any(|name| name.ends_with("_create_users_table")),
        "{recorded:?}"
    );
}

#[laravel::test]
async fn a_migration_from_a_newer_version_stops_the_start(_app: Application) {
    let name = "2099_01_01_000000_from_a_newer_version";
    db::query!("INSERT INTO migrations (migration, batch) VALUES ({name}, 99)")
        .statement()
        .await
        .unwrap();
    let error = app::migrations::start_check().await.unwrap_err();
    assert!(error.to_string().contains(name), "{error}");
    assert!(error.to_string().contains("MIG-06"), "{error}");
}

// `migrate:safe` starts this binary's own `migrate --force`. Under test the
// binary is this test harness, which refuses the option `--force` and exits
// non-zero: the command then reports the failed child. The real migration
// under the lock runs twice at once in the E2E job's start step.

#[laravel::test]
async fn migrate_safe_runs_the_child_under_the_lock_and_reports_its_failure(app: Application) {
    app.command("migrate:safe")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("migrate failed");
}

#[laravel::test]
async fn migrate_safe_refuses_a_database_of_a_newer_version_before_migrating(app: Application) {
    let name = "2099_01_01_000000_from_a_newer_version";
    db::query!("INSERT INTO migrations (migration, batch) VALUES ({name}, 99)")
        .statement()
        .await
        .unwrap();
    app.command("migrate:safe")
        .await
        .assert_exit_code(1)
        .assert_error_output_contains(name)
        .assert_error_output_missing("migrate failed");
}

#[laravel::test]
async fn migrate_safe_refuses_half_a_runtime_login_before_migrating(app: Application) {
    app.command_args(["migrate:safe", "--runtime-login", "ulb_app"])
        .await
        .assert_exit_code(1)
        .assert_error_output_contains("go together")
        .assert_error_output_missing("migrate failed");
    app.command_args([
        "migrate:safe",
        "--runtime-login",
        "ulb_app",
        "--runtime-password-file",
        "/nonexistent/ulb-pw",
    ])
    .await
    .assert_exit_code(1)
    .assert_error_output_contains("cannot read")
    .assert_error_output_missing("migrate failed");
}
