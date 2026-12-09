use app::models::User;
use laravel::testing::prelude::*;

// Found 2026-12-08: a second `docker compose --profile demo up` failed in the
// seed job on the unique e-mail index; the demo seed must run again safely.
#[laravel::test]
async fn the_default_seeder_can_run_twice(_app: Application) {
    app::seeders::database().await.unwrap();
    app::seeders::database().await.unwrap();
    let users = User::query()
        .filter(User::email.eq("test@example.com"))
        .count()
        .await
        .unwrap();
    assert_eq!(users, 1);
}
