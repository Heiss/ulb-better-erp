//! Information class of the event rows (SEC-01, `okf/architecture/zones.md`).

use ulb_core::{Classified, InformationClass};

use super::ArtifactEvent;

/// An event holds the state of its artifact, so it is intranet data like
/// the artifacts of zone N [D]; a V3 artifact's events exist only in the
/// database of zone V3. Who sees an event is decided by the artifact's
/// resolver: only viewers of the artifact see its history.
impl Classified for ArtifactEvent {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use ulb_core::{Definition, InformationClass, Zone};

    use super::ArtifactEvent;

    #[test]
    fn events_are_intranet_rows_of_zone_n() {
        let definition = Definition::of::<ArtifactEvent>("artifact_events");
        assert_eq!(definition.check(Zone::N), Ok(InformationClass::V2));
    }
}
