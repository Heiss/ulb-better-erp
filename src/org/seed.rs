//! Generic two-tier organisation for demos and local work. Invented names
//! only (GEN-01: a real organisation is configuration, not code).

use laravel::db::seeder;
use laravel::model::create;
use laravel::prelude::*;

use super::{OrgUnit, OrgUnitKind};

/// Levels: key, German label, isolated, owns services.
const KINDS: [(&str, &str, bool, bool); 6] = [
    ("directorate", "Direktion", false, false),
    ("division", "Dezernat", false, false),
    ("staff-unit", "Stabsreferat", false, false),
    ("department", "Abteilung", false, false),
    ("team", "Team", false, true),
    ("institute", "Institut", true, false),
];

/// Units: name, level key, index of the parent in this list.
const UNITS: [(&str, &str, Option<usize>); 9] = [
    ("Direktion", "directorate", None),
    ("Dezernat 1", "division", Some(0)),
    ("Abteilung 1.1", "department", Some(1)),
    ("Team 1.1.1", "team", Some(2)),
    ("Team 1.1.2", "team", Some(2)),
    ("Stabsreferat", "staff-unit", Some(0)),
    ("Institut A", "institute", Some(0)),
    ("Team A.1", "team", Some(6)),
    ("Institut B", "institute", Some(0)),
];

/// Seeds the levels and the tree once; does nothing if levels exist.
#[seeder]
pub async fn organisation() -> laravel::Result<()> {
    if OrgUnitKind::query().count().await? > 0 {
        return Ok(());
    }
    let mut kinds = Vec::new();
    for (key, label, isolated, owns_services) in KINDS {
        kinds.push(
            create!(OrgUnitKind {
                key: key,
                label: label,
                isolated: isolated,
                owns_services: owns_services
            })
            .await?,
        );
    }
    let mut units: Vec<OrgUnit> = Vec::new();
    for (name, kind, parent) in UNITS {
        let kind_id = kinds.iter().find(|k| k.key == kind).map(|k| k.id).or_abort(500)?;
        let parent_id = parent.map(|index| units[index].id);
        units.push(
            create!(OrgUnit {
                parent_id: parent_id,
                kind_id: kind_id,
                name: name
            })
            .await?,
        );
    }
    Ok(())
}
