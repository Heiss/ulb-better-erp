//! Information class of the outbox rows (SEC-01, `okf/architecture/zones.md`).

use ulb_core::{Classified, InformationClass};

use super::OutboxEntry;

/// A payload holds what a notification says (a ticket title, a mail text):
/// intranet data [D]. An effect of a V3 change is recorded in the database
/// of zone V3, so zone N's outbox never holds V3 payloads.
impl Classified for OutboxEntry {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use super::OutboxEntry;
    use ulb_core::{Definition, InformationClass, Zone};

    #[test]
    fn outbox_entries_are_intranet_rows_of_zone_n() {
        assert_eq!(
            Definition::of::<OutboxEntry>("outbox_entries").check(Zone::N),
            Ok(InformationClass::V2)
        );
    }
}
