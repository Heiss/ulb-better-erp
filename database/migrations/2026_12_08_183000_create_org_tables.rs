//! Organisation units, their levels, members and releases (#7,
//! `okf/architecture/organisation.md`).

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("org_unit_kinds", |table| {
            table.id();
            table.string("key").unique();
            table.string("label");
            table.boolean("isolated").default(false);
            table.boolean("owns_services").default(false);
            table.timestamps();
        })
        .await?;

    tx.schema()
        .create("org_units", |table| {
            table.id();
            table.foreign_id("parent_id").nullable().references("org_units").restrict_on_delete();
            table.foreign_id("kind_id").references("org_unit_kinds").restrict_on_delete();
            table.string("name");
            table.timestamps();

            table.index(["parent_id"]);
        })
        .await?;

    // One root at most: the organisation itself (OrgTree::new checks the same).
    tx.query("CREATE UNIQUE INDEX org_units_single_root ON org_units ((parent_id IS NULL)) WHERE parent_id IS NULL")
        .statement()
        .await?;

    tx.schema()
        .create("org_unit_members", |table| {
            table.id();
            table.foreign_id("org_unit_id").references("org_units").cascade_on_delete();
            table.foreign_id("user_id").constrained().cascade_on_delete();
            // Interim right to edit the unit and below; roles (#9) replace it.
            table.boolean("manages").default(false);
            table.timestamps();

            table.unique(["org_unit_id", "user_id"]);
            table.index(["user_id"]);
        })
        .await?;

    tx.schema()
        .create("org_unit_shares", |table| {
            table.id();
            table.foreign_id("from_unit_id").references("org_units").cascade_on_delete();
            table.foreign_id("to_unit_id").references("org_units").cascade_on_delete();
            table.timestamps();

            table.unique(["from_unit_id", "to_unit_id"]);
        })
        .await
}
