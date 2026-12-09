//! Information class of the flag rows (SEC-01, `okf/architecture/zones.md`).

use ulb_core::{Classified, InformationClass};

use super::V4Flag;

/// A flag row holds only the artifact's ID and who flagged it, never the
/// content: intranet data [D]. The row of a V3 artifact exists only in the
/// database of zone V3.
impl Classified for V4Flag {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use ulb_core::{Definition, InformationClass, Zone};

    use super::V4Flag;

    #[test]
    fn flags_are_intranet_rows_of_zone_n() {
        let definition = Definition::of::<V4Flag>("v4_flags");
        assert_eq!(definition.check(Zone::N), Ok(InformationClass::V2));
    }
}
