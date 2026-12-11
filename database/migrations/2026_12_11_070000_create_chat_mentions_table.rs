//! Mentions in the chat (#31, CHT-05, `okf/architecture/chat.md`): one row
//! per mentioned person and message, the in-app notification of that
//! person until they mark it read. New table; existing data is not touched.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("chat_mentions", |table| {
            table.id();
            // A mention goes with its message (and so with its space).
            table.foreign_id("message_id").references("chat_messages").cascade_on_delete();
            // Accounts are disabled, never deleted (#8).
            table.foreign_id("user_id").references("users").restrict_on_delete();
            table.timestamp("read_at").nullable();
            table.timestamps();

            // A person is mentioned at most once per message.
            table.unique(["message_id", "user_id"]);
            // "My mentions", newest first.
            table.index(["user_id", "id"]);
        })
        .await?;
    Ok(())
}
