//! Roles (#9) replace the interim manager flag of organisation members
//! (#7). Existing data: every member with `manages = true` gets the role
//! "Leitung (Org-Flag)", owned by the root, for the same unit; the role holds
//! what the flag allowed (units, members, releases, persons, levels at the
//! root, handing the right on). Then the column is dropped.

use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "INSERT INTO roles (org_unit_id, name, created_at, updated_at) \
         SELECT id, 'Leitung (Org-Flag)', now(), now() FROM org_units \
         WHERE parent_id IS NULL AND EXISTS (SELECT 1 FROM org_unit_members WHERE manages)",
    )
    .statement()
    .await?;
    tx.query(
        "INSERT INTO role_permissions (role_id, permission, created_at, updated_at) \
         SELECT roles.id, key, now(), now() FROM roles, unnest(ARRAY[\
         'core.roles.assign', 'core.roles.manage', 'org.kinds.manage', 'org.members.manage', \
         'org.people.view', 'org.shares.manage', 'org.units.isolate', 'org.units.manage']) AS key \
         WHERE roles.name = 'Leitung (Org-Flag)'",
    )
    .statement()
    .await?;
    tx.query(
        "INSERT INTO role_assignments (role_id, user_id, org_unit_id, created_at, updated_at) \
         SELECT roles.id, members.user_id, members.org_unit_id, now(), now() \
         FROM org_unit_members AS members, roles \
         WHERE members.manages AND roles.name = 'Leitung (Org-Flag)'",
    )
    .statement()
    .await?;
    tx.schema()
        .alter("org_unit_members", |table| {
            table.drop_column("manages");
        })
        .await
}
