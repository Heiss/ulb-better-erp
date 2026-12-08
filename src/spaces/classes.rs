//! Information classes of the spaces' rows (SEC-01, `okf/architecture/zones.md`).

use ulb_core::{Classified, InformationClass};

use super::{Space, SpaceSection};

/// The rows that describe a space are intranet data [D]. A V3 space's rows
/// exist only in the database of zone V3, because zone N refuses V3 spaces.
impl Classified for Space {
    const CLASS: InformationClass = InformationClass::V2;
}

/// Section names are intranet data, as the space's own row [D].
impl Classified for SpaceSection {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use crate::spaces::{Space, SpaceSection};
    use ulb_core::{Definition, InformationClass, Zone};

    #[test]
    fn spaces_and_sections_are_intranet_rows_of_zone_n() {
        for definition in [
            Definition::of::<Space>("spaces"),
            Definition::of::<SpaceSection>("space_sections"),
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
