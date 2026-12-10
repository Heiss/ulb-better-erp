//! Bundle mail-gateway (#41, TKT-11, `okf/architecture/mail-gateway.md`):
//! mails taken from function mailboxes, their attachments, and the read
//! position per mailbox. New tables; existing data is not touched.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("mail_gateway_messages", |table| {
            table.id();
            table.string("mailbox").length(254);
            table.string("message_id").length(250);
            table.string("from_address").length(254);
            table.string("from_name").length(100).nullable();
            table.string("reply_to").length(254);
            table.text("to_addresses");
            table.text("cc_addresses");
            table.string("subject").length(998);
            table.text("text_body");
            table.text("html_body").nullable();
            table.boolean("cut").default(false);
            table.string("in_reply_to").length(250).nullable();
            table.text("references");
            table.big_integer("sent_at").nullable();
            table.string("automatic").length(255).nullable();
            table.string("received_at").length(20);
            table.timestamps();

            // A mail is taken once per mailbox, however often it is found.
            table.unique(["mailbox", "message_id"]);
            // Threads: answers find the mail they answer.
            table.index(["message_id"]);
        })
        .await?;
    tx.schema()
        .create("mail_gateway_attachments", |table| {
            table.id();
            table.foreign_id("message_id").references("mail_gateway_messages").cascade_on_delete();
            table.integer("position");
            table.string("name").length(255);
            table.string("content_type").length(255);
            table.big_integer("size");
            table.binary("content");
            table.timestamps();

            table.unique(["message_id", "position"]);
        })
        .await?;
    tx.schema()
        .create("mail_gateway_mailboxes", |table| {
            table.id();
            table.string("address").length(254).unique();
            table.string("received_until").length(20);
            table.timestamp("last_polled_at").nullable();
            table.text("last_error").nullable();
            table.timestamps();
        })
        .await
}
