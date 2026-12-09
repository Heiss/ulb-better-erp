//! Information class of the flag rows (SEC-01, `okf/architecture/zones.md`).

use ulb_core::{Classified, InformationClass};

use super::{V4Flag, V4FlagAudit};

/// A flag row holds only the artifact's ID and who flagged it, never the
/// content: intranet data [D]. The row of a V3 artifact exists only in the
/// database of zone V3.
impl Classified for V4Flag {
    const CLASS: InformationClass = InformationClass::V2;
}

/// The audit names who flagged; it is intranet data that only the review
/// role reads [D].
impl Classified for V4FlagAudit {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use ulb_core::{Definition, InformationClass, Zone};

    use super::{V4Flag, V4FlagAudit};

    #[test]
    fn flags_are_intranet_rows_of_zone_n() {
        for definition in [
            Definition::of::<V4Flag>("v4_flags"),
            Definition::of::<V4FlagAudit>("v4_flag_audits"),
        ] {
            assert_eq!(
                definition.check(Zone::N),
                Ok(InformationClass::V2),
                "{}",
                definition.name()
            );
        }
    }
}
