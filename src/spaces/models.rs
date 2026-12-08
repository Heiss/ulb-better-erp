use laravel::model::model;
use laravel::time::Timestamp;
use ulb_core::{Classified, InformationClass};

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

/// The rows that describe a space are intranet data [D]. A V3 space's rows
/// exist only in the database of zone V3, because zone N refuses V3 spaces.
impl Classified for Space {
    const CLASS: InformationClass = InformationClass::V2;
}

/// Section names are intranet data, as the space's own row [D].
impl Classified for SpaceSection {
    const CLASS: InformationClass = InformationClass::V2;
}
