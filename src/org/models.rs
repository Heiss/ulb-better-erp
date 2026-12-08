use laravel::model::model;
use laravel::time::Timestamp;

/// A level of the organisation (directorate, division, team, institute ...).
/// Levels are rows, so other organisations bring their own (GEN-01).
#[model(table = "org_unit_kinds")]
pub struct OrgUnitKind {
    pub id: u64,
    pub key: String,
    pub label: String,
    #[default]
    pub isolated: bool,
    #[default]
    pub owns_services: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A node of the organisation tree; `parent_id` is `None` only for the root.
#[model(table = "org_units")]
pub struct OrgUnit {
    pub id: u64,
    pub parent_id: Option<u64>,
    pub kind_id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A user working in a unit. A user may belong to several units.
/// `manages` is the interim right to edit the unit and everything below it,
/// until roles (#9) replace it.
#[model(table = "org_unit_members")]
pub struct OrgUnitMember {
    pub id: u64,
    pub org_unit_id: u64,
    pub user_id: u64,
    #[default]
    pub manages: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// An explicit release of the data of `from_unit_id` (and below) to
/// `to_unit_id` (and below).
#[model(table = "org_unit_shares")]
pub struct OrgUnitShare {
    pub id: u64,
    pub from_unit_id: u64,
    pub to_unit_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
