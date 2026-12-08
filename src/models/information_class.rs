//! Information classes of the application's models (SEC-01,
//! `okf/architecture/zones.md`). `cargo xtask check-classes` fails for a
//! model without an `impl Classified` here or next to it.

use ulb_core::{Classified, InformationClass};

use super::User;

/// Accounts of staff: intranet data, zone N [D].
impl Classified for User {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use super::User;
    use ulb_core::{Definition, InformationClass, Zone};

    #[test]
    fn user_is_intranet_data_of_zone_n() {
        assert_eq!(
            Definition::of::<User>("users").check(Zone::Normal),
            Ok(InformationClass::V2)
        );
    }
}
