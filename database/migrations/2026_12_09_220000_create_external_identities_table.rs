//! Links of external persons to accounts (#207, RCH-02,
//! `okf/architecture/roles.md`). A new table; existing data is not
//! touched. One row per person of an external source, such as a GitLab
//! user name, that a bundle linked to an account; the history then treats
//! that person's events as the account's. `user_id` has no foreign key,
//! like the event log: a link outlives a deleted account, which is then a
//! person without a unit.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("external_identities", |table| {
            table.id();
            table.string("source").length(32);
            table.string("name").length(255);
            table.big_integer("user_id");
            table.timestamps();

            // One account per external person; a new link replaces the old.
            table.unique(["source", "name"]);
            table.index(["user_id"]);
        })
        .await?;
    Ok(())
}
