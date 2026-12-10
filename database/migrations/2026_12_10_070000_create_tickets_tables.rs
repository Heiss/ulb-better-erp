//! The platform's own ticket store (#49, TKT-01 to TKT-04, R3,
//! `okf/architecture/tickets.md`): one desk per space, tickets in a space,
//! entries per ticket. New tables; existing data is not touched.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ticket_desks", |table| {
            table.id();
            // A desk goes with its space; one desk per space.
            table.foreign_id("space_id").references("spaces").cascade_on_delete();
            // The name requesters see, such as "IT-Service".
            table.string("name").length(80);
            // Only an open desk takes new requests.
            table.boolean("open").default(false);
            table.timestamps();

            table.unique(["space_id"]);
        })
        .await?;
    tx.schema()
        .create("tickets", |table| {
            table.id();
            // A ticket goes with its space.
            table.foreign_id("space_id").references("spaces").cascade_on_delete();
            // Accounts are disabled, never deleted (#8): a ticket keeps its requester.
            table.foreign_id("requester_id").nullable().references("users").restrict_on_delete();
            // A requester known only by mail address (TKT-11, mail intake).
            table.string("requester_email").length(254).nullable();
            table.string("subject").length(200);
            // `portal` or `mail`.
            table.string("channel").length(16);
            table.string("status").length(32).default("new");
            table.timestamps();

            // Newest first in a space, and per requester.
            table.index(["space_id", "id"]);
            table.index(["requester_id", "id"]);
        })
        .await?;
    tx.schema()
        .create("ticket_entries", |table| {
            table.id();
            table.foreign_id("ticket_id").references("tickets").cascade_on_delete();
            // `requester` or `team`.
            table.string("side").length(16);
            table.foreign_id("author_id").nullable().references("users").restrict_on_delete();
            table.text("body");
            table.timestamps();

            table.index(["ticket_id", "id"]);
        })
        .await?;
    Ok(())
}
