//! Chat messages per space, threads per artifact (#30, CHT-01,
//! `okf/architecture/chat.md`). A new table; existing data is not touched.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chat_messages", |table| {
            table.id();
            // The chat goes with its space.
            table.foreign_id("space_id").references("spaces").cascade_on_delete();
            // Accounts are disabled, never deleted (#8): a message keeps its author.
            table.foreign_id("author_id").references("users").restrict_on_delete();
            // The artifact ID of the thread (`WI-405`), null in the space chat.
            table.string("thread").length(22).nullable();
            table.text("body");
            table.timestamps();

            // Newest first in a space, and in a thread of a space.
            table.index(["space_id", "id"]);
            table.index(["space_id", "thread", "id"]);
        })
        .await
}
