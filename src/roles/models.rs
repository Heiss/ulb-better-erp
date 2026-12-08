use laravel::model::model;
use laravel::time::Timestamp;
use ulb_core::{Classified, InformationClass};

/// A role defined at run time, owned by a unit and usable only below it.
#[model(table = "roles")]
pub struct Role {
    pub id: u64,
    pub org_unit_id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Roles are part of the organisation's set-up: intranet data [D].
impl Classified for Role {
    const CLASS: InformationClass = InformationClass::V2;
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

/// Which keys a role holds: configuration, intranet data [D].
impl Classified for RolePermission {
    const CLASS: InformationClass = InformationClass::V2;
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

/// Who holds which role where is directory data like membership (V2), not
/// personnel data [D]; the commands still show it only to people with a
/// right in the scope.
impl Classified for RoleAssignment {
    const CLASS: InformationClass = InformationClass::V2;
}
