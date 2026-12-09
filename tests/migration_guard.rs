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
