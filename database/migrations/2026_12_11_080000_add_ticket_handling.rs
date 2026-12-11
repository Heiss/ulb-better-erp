//! Handling of tickets (#50, TKT-05, `okf/architecture/tickets.md`):
//! deadlines from the SLA or by hand, internal notes, text blocks per
//! space. New nullable or defaulted columns and a new table; existing rows
//! keep their meaning (no deadline, every entry public).

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .alter("tickets", |table| {
            // Computed by the SLA (bundle sla-workflows).
            table.timestamp("sla_due_at").nullable();
            // Set by hand by the team; wins over the SLA's.
            table.timestamp("manual_due_at").nullable();
        })
        .await?;
    tx.schema()
        .alter("ticket_entries", |table| {
            // An internal note of the team: never shown or sent to the requester.
            table.boolean("internal").default(false);
        })
        .await?;
    tx.schema()
        .create("ticket_text_blocks", |table| {
            table.id();
            // A space's team keeps its own text blocks.
            table.foreign_id("space_id").references("spaces").cascade_on_delete();
            table.string("title").length(80);
            // The template with placeholders such as {{ticket}}.
            table.text("body");
            table.timestamps();

            table.index(["space_id", "title"]);
        })
        .await?;
    Ok(())
}
