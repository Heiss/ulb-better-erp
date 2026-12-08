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
        let units = OrgUnit::query()
            .filter(OrgUnit::id.is_in(&lookup.numbers))
            .get()
            .await?;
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
                    },
                )
            })
            .collect())
    })
}
