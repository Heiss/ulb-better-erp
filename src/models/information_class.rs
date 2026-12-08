//! Information classes of the application's models (SEC-01,
//! `okf/architecture/zones.md`). New models declare their class in their
//! own file; the models below got theirs here because they were built in
//! parallel with the classes (#6, #7, #8).

use ulb_core::{Classified, InformationClass};

use super::User;
use crate::org::{OrgUnit, OrgUnitKind, OrgUnitMember, OrgUnitShare};

/// Accounts of staff: intranet data of zone N [D].
impl Classified for User {
    const CLASS: InformationClass = InformationClass::V2;
}

/// Kinds of organisation units: intranet configuration [D].
impl Classified for OrgUnitKind {
    const CLASS: InformationClass = InformationClass::V2;
}

/// Organisation units and institutes: intranet data [D].
impl Classified for OrgUnit {
    const CLASS: InformationClass = InformationClass::V2;
}

/// Who belongs to which unit: directory data, intranet [D].
impl Classified for OrgUnitMember {
    const CLASS: InformationClass = InformationClass::V2;
}

/// Shares between units: intranet data [D].
impl Classified for OrgUnitShare {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use super::{OrgUnit, OrgUnitKind, OrgUnitMember, OrgUnitShare, User};
    use ulb_core::{Definition, InformationClass, Zone};

    #[test]
    fn user_and_organisation_are_intranet_data_of_zone_n() {
        let definitions = [
            Definition::of::<User>("users"),
            Definition::of::<OrgUnitKind>("org_unit_kinds"),
            Definition::of::<OrgUnit>("org_units"),
            Definition::of::<OrgUnitMember>("org_unit_members"),
            Definition::of::<OrgUnitShare>("org_unit_shares"),
        ];
        for definition in definitions {
            assert_eq!(
                definition.check(Zone::N),
                Ok(InformationClass::V2),
                "{}",
                definition.name()
            );
        }
    }
}
