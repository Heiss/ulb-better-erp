//! Demo set `core-org`: the generic organisation of the seeder
//! `organisation` and the demo accounts in it.

use super::{join, organisation, unit_by_ref};
use crate::identity::demo::account;
use crate::registry::demo::{DemoContext, DemoFuture, DemoSet};

/// Account, unit, whether it leads the unit (role "Leitung").
const MEMBERS: [(&str, &str, bool); 5] = [
    ("anna.weber@example.org", "Abteilung 1.1", true),
    ("ben.schulz@example.org", "Team 1.1.1", true),
    ("clara.hoffmann@example.org", "Team 1.1.1", false),
    ("david.krueger@example.org", "Team 1.1.2", true),
    ("eva.lindner@example.org", "Team A.1", false),
];

inventory::submit! {
    DemoSet {
        key: "core-org",
        depends_on: &["core-identity"],
        description: "Organisation: directorate, division, department, teams, institutes; members and leads",
        seed: seed_org,
    }
}

fn seed_org(_: &DemoContext) -> DemoFuture<'_> {
    Box::pin(async {
        organisation().await?;
        for (email, unit, manages) in MEMBERS {
            let user = account(email).await?;
            let unit = unit_by_ref(unit)
                .await?
                .map_err(|problem| laravel::abort_with(500, problem))?;
            join(&unit, user.id, manages).await?;
        }
        Ok(())
    })
}
