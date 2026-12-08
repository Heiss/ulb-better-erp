//! Links between any two artifacts (#11, `okf/architecture/references.md`).
//! A link has no direction: `a` is the smaller ID, so a pair is stored once.
//! A new table; existing data is not touched.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("reference_links", |table| {
            table.id();
            table.string("a_prefix").length(6);
            table.big_integer("a_number");
            table.string("b_prefix").length(6);
            table.big_integer("b_number");
            table.foreign_id("created_by").nullable().references("users").null_on_delete();
            table.timestamps();

            table.unique(["a_prefix", "a_number", "b_prefix", "b_number"]);
            table.index(["b_prefix", "b_number"]);
        })
        .await
}
