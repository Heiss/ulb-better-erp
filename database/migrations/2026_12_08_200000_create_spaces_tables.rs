//! Spaces of teams and their sections (#10, `okf/architecture/spaces.md`).
//! New tables, existing data is not touched.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("spaces", |table| {
            table.id();
            // One space per team (R1); a unit with a space is not deleted.
            table.foreign_id("team_id").references("org_units").restrict_on_delete();
            table.string("name");
            table.string("class");
            table.timestamps();

            table.unique(["team_id"]);
        })
        .await?;

    // V4 is never stored; V3 only in zone V3, which the application checks.
    tx.query("ALTER TABLE spaces ADD CONSTRAINT spaces_class_known CHECK (class IN ('V1', 'V2', 'V3'))")
        .statement()
        .await?;

    tx.schema()
        .create("space_sections", |table| {
            table.id();
            table.foreign_id("space_id").references("spaces").cascade_on_delete();
            table.string("name");
            table.timestamps();

            table.index(["space_id"]);
        })
        .await?;

    // Section names are unique in a space regardless of case (also checked under the lock).
    tx.query("CREATE UNIQUE INDEX space_sections_unique_name ON space_sections (space_id, lower(name))")
        .statement()
        .await?;
    Ok(())
}
