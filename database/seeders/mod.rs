use laravel::db::seeder;
use laravel::model::create;

use crate::models::User;

/// Demo data. Runs on every `docker compose --env-file demo.env up`, so every
/// record is found or created, never inserted twice.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    User::first_or_create(
        User::email.eq("test@example.com"),
        create!(User::factory() {
            name: "Test User",
            email: "test@example.com",
        }),
    )
    .await?;

    Ok(())
}
