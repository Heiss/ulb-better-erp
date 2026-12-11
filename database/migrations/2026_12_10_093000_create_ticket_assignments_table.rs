//! Distribution of tickets (#52, TKT-10, `okf/architecture/tickets.md`):
//! who holds a ticket. One holder per ticket at any time (unique
//! `ticket_id`), so two people taking the same ticket at once cannot both
//! win. New table; existing data is not touched.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("ticket_assignments", |table| {
            table.id();
            // An assignment goes with its ticket; at most one per ticket.
            table.foreign_id("ticket_id").references("tickets").cascade_on_delete();
            // Accounts are disabled, never deleted (#8).
            table.foreign_id("assignee_id").references("users").restrict_on_delete();
            table.timestamps();

            table.unique(["ticket_id"]);
            // "My tickets" of a person.
            table.index(["assignee_id", "ticket_id"]);
        })
        .await?;
    Ok(())
}
