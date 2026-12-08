use laravel::db::AnyTransaction;

// Registry (#13): a stored switch per bundle and scope; space 0 is the whole
// instance. A new table, existing data is not touched.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bundle_switches", |table| {
            table.id();
            table.string("bundle").length(32);
            table.big_integer("space_id").default(0);
            table.boolean("enabled");
            table.timestamps();
            table.unique(["bundle", "space_id"]);
        })
        .await
}
