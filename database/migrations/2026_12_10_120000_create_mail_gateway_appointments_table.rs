//! Bundle mail-gateway, slice #42 (SVC-05, `okf/architecture/mail-gateway.md`):
//! the platform's appointments and the state of their copy in Exchange.
//! A new table; existing data is not touched.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("mail_gateway_appointments", |table| {
            table.id();
            table.string("key").length(120).unique();
            table.string("subject").length(255);
            table.text("text_body");
            table.string("starts_at").length(20);
            table.string("ends_at").length(20);
            table.string("location").length(255).nullable();
            table.text("attendees");
            table.boolean("cancelled").default(false);
            table.big_integer("version");
            table.big_integer("synced_version").default(0);
            table.text("item_id").nullable();
            table.string("mailbox").length(254).nullable();
            table.text("last_error").nullable();
            table.timestamps();

            // The calendar list orders by start.
            table.index(["starts_at"]);
        })
        .await
}
