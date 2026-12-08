use laravel::db::AnyTransaction;

// Two zones (#16): the second factor of zone V3, one per person. The table
// exists in both zones and stays empty in zone N. A new table, existing
// data is not touched.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("zone_second_factors", |table| {
            table.id();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table.text("secret");
            table.big_integer("last_step").nullable();
            table.timestamps();
            table.unique(["user_id"]);
        })
        .await
}
