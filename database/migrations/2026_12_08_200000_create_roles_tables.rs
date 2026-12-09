//! Roles defined at run time, their permissions and their assignments per
//! organisation unit (#9, `okf/architecture/roles.md`). New tables only;
//! existing data is not touched.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("roles", |table| {
            table.id();
            // The unit that owns the role; the role is usable only below it.
            table.foreign_id("org_unit_id").references("org_units").restrict_on_delete();
            table.string("name");
            table.timestamps();

            table.unique(["org_unit_id", "name"]);
        })
        .await?;

    tx.schema()
        .create("role_permissions", |table| {
            table.id();
            table.foreign_id("role_id").references("roles").cascade_on_delete();
            // A key declared in code, such as `org.members.manage`.
            table.string("permission");
            table.timestamps();

            table.unique(["role_id", "permission"]);
        })
        .await?;

    tx.schema()
        .create("role_assignments", |table| {
            table.id();
            table.foreign_id("role_id").references("roles").restrict_on_delete();
            // Restrict: deleting an account must not silently remove the
            // last administrator (rule 4); accounts are disabled instead (#8).
            table.foreign_id("user_id").constrained().restrict_on_delete();
            // The scope: the unit the role holds for, with everything below.
            table.foreign_id("org_unit_id").references("org_units").restrict_on_delete();
            table.timestamps();

            table.unique(["role_id", "user_id", "org_unit_id"]);
            table.index(["user_id"]);
            table.index(["org_unit_id"]);
        })
        .await
}
