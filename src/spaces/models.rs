use laravel::model::model;
use laravel::time::Timestamp;

/// The space of a team (#10). `class` is `V1`, `V2` or `V3`; everything in
/// the space has at least that class. One space per team (unique index).
#[model(table = "spaces")]
pub struct Space {
    pub id: u64,
    pub team_id: u64,
    pub name: String,
    pub class: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A section of a space: one of the team's services (BRD-05, R1). The
/// service catalogue (#92) links its services to sections.
#[model(table = "space_sections")]
pub struct SpaceSection {
    pub id: u64,
    pub space_id: u64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
