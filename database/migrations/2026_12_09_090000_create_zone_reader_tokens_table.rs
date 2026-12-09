use laravel::db::AnyTransaction;

// Read-only account of zone V3 on zone N's API (#159): the SHA-256 hash of
// each technical account's token, one per account. The table exists in both
// zones and stays empty in zone V3. A new table, existing data is not touched.
pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("zone_reader_tokens", |table| {
            table.id();
            table.foreign_id("user_id").references("users").cascade_on_delete();
            table.string("token_hash");
            table.timestamps();
            table.unique(["user_id"]);
            table.unique(["token_hash"]);
        })
        .await
}
