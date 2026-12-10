//! Files of a space (#33, bundle `files`, CHT-07, GRD-04). A new table;
//! existing data is not touched. The row describes the file, its bytes
//! live in the file store; deleting a space is not possible yet, so the
//! foreign key only guards against a wrong id.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("space_files", |table| {
            table.id();
            table.foreign_id("space_id").references("spaces").restrict_on_delete();
            table.string("name").length(255);
            table.big_integer("size");
            table.string("content_type").length(127);
            table.string("origin").length(16);
            table.big_integer("uploaded_by");
            table.timestamps();

            table.index(["space_id", "id"]);
        })
        .await?;
    tx.query(
        "ALTER TABLE space_files ADD CONSTRAINT space_files_origin_known \
         CHECK (origin IN ('upload', 'work-item', 'wiki', 'chat', 'ticket'))",
    )
    .statement()
    .await?;
    tx.query("ALTER TABLE space_files ADD CONSTRAINT space_files_size_known CHECK (size >= 0 AND size <= 10485760)")
        .statement()
        .await?;
    Ok(())
}
