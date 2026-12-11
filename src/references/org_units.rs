//! Organisation units as artifacts with IDs `ORG-<id>` (#11). The chart is
//! readable by every signed-in account (`okf/architecture/organisation.md`),
//! so every existing unit resolves for every viewer. It lives here, not in
//! `src/org/`, so this slice does not edit the organisation's module list.

use ulb_core::InformationClass;
use ulb_core::registry::CORE;

use super::{ArtifactType, Badge, Lookup, ResolveFuture};
use crate::org::{OrgUnit, OrgUnitKind};

inventory::submit! {
    ArtifactType {
        prefix: "ORG",
        bundle: CORE,
        label: "Organisationseinheit",
        class: InformationClass::V2,
        resolve,
    }
}

fn resolve(lookup: Lookup) -> ResolveFuture {
    Box::pin(async move {
        // A unit below one flagged "möglicherweise V4" is hidden with it (#116).
        let hidden = crate::org::hidden_by_flag(lookup.user_id).await?;
        let numbers: Vec<u64> = lookup.numbers.into_iter().filter(|n| !hidden.contains(n)).collect();
        let units = OrgUnit::query().filter(OrgUnit::id.is_in(&numbers)).get().await?;
        let kinds = OrgUnitKind::all().await?;
        Ok(units
            .into_iter()
            .map(|unit| {
                let kind = kinds
                    .iter()
                    .find(|kind| kind.id == unit.kind_id)
                    .map_or("Einheit", |kind| kind.label.as_str());
                let summary = match unit.parent_id {
                    Some(parent) => format!("{kind}, gehört zu ORG-{parent}"),
                    None => format!("{kind}, oberste Einheit"),
                };
                (
                    unit.id,
                    Badge {
                        title: unit.name,
                        summary,
                        url: format!("/references/ORG-{}", unit.id),
                        class: InformationClass::V2,
                        space: None,
                    },
                )
            })
            .collect())
    })
}

// A unit is its own owning unit (#207): an external person who changed
// `ORG-<id>` is named to the viewers of that unit's persons.
inventory::submit! {
    crate::events::log::owners::OwnedType {
        prefix: "ORG",
        owner: |number| Box::pin(async move {
            Ok(OrgUnit::query().filter(OrgUnit::id.eq(number)).first().await?.map(|unit| unit.id))
        }),
    }
}
