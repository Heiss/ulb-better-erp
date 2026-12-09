//! Information class of the second factor's rows (SEC-01, `okf/architecture/zones.md`).

use ulb_core::{Classified, InformationClass};

use super::ZoneSecondFactor;

/// A credential of zone V3; its rows exist only in zone V3's database [D].
impl Classified for ZoneSecondFactor {
    const CLASS: InformationClass = InformationClass::V3;
}

#[cfg(test)]
mod tests {
    use super::ZoneSecondFactor;
    use ulb_core::{Definition, InformationClass, Zone};

    #[test]
    fn second_factors_live_only_in_zone_v3() {
        let definition = Definition::of::<ZoneSecondFactor>("zone_second_factors");
        assert_eq!(definition.check(Zone::V3), Ok(InformationClass::V3));
        assert!(definition.check(Zone::N).is_err());
    }
}
