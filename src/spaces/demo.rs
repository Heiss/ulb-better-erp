//! Demo set `core-spaces`: one space for each demo team.

use ulb_core::InformationClass;

use super::{Space, create_space};
use crate::org::unit_by_ref;
use crate::registry::demo::{DemoContext, DemoFuture, DemoSet};

/// Team, space name, information class.
const SPACES: [(&str, &str, InformationClass); 3] = [
    ("Team 1.1.1", "Katalogdienste", InformationClass::V2),
    ("Team 1.1.2", "Digitale Sammlungen", InformationClass::V2),
    ("Team A.1", "Offene Lehrmaterialien", InformationClass::V1),
];

inventory::submit! {
    DemoSet {
        key: "core-spaces",
        depends_on: &["core-org"],
        description: "A space for each demo team",
        seed: seed_spaces,
    }
}

fn seed_spaces(_: &DemoContext) -> DemoFuture<'_> {
    Box::pin(async {
        for (team, name, class) in SPACES {
            let team = unit_by_ref(team)
                .await?
                .map_err(|problem| laravel::abort_with(500, problem))?;
            if Space::query().filter(Space::team_id.eq(team.id)).count().await? == 0 {
                create_space(team.id, name, class).await?;
            }
        }
        Ok(())
    })
}
