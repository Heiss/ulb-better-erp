use laravel::model::model;
use laravel::time::Timestamp;

/// A role defined at run time, owned by a unit and usable only below it.
#[model(table = "roles")]
pub struct Role {
    pub id: u64,
    pub org_unit_id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// One permission key of a role.
#[model(table = "role_permissions")]
pub struct RolePermission {
    pub id: u64,
    pub role_id: u64,
    pub permission: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A role given to a user for a unit and everything below it.
#[model(table = "role_assignments")]
pub struct RoleAssignment {
    pub id: u64,
    pub role_id: u64,
    pub user_id: u64,
    pub org_unit_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
