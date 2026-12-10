//! Links between organisation units and GitLab groups (#18, GRD-10,
//! `okf/architecture/gitlab-sync.md`). A new table; existing data is not
//! touched. One link per unit and per group; deleting a unit deletes its
//! link.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("gitlab_group_links", |table| {
            table.id();
            table.foreign_id("org_unit_id").unique().references("org_units").cascade_on_delete();
            table.big_integer("group_id").unique();
            table.string("group_path").length(255);
            table.string("level").length(16);
            table.timestamps();
        })
        .await?;
    tx.query(
        "ALTER TABLE gitlab_group_links ADD CONSTRAINT gitlab_group_links_level_known \
         CHECK (level IN ('department', 'team'))",
    )
    .statement()
    .await?;
    Ok(())
}
