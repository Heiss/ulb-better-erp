//! Information classes of the skeleton's models (SEC-01,
//! `okf/architecture/zones.md`). New models declare their class in their
//! own file; `User` keeps it here until the sign-in work (#8) gives
//! `user.rs` tests of its own, so this change stays off its coverage.

use ulb_core::{Classified, InformationClass};

use super::User;

/// Accounts of staff: intranet data of zone N [D].
impl Classified for User {
    const CLASS: InformationClass = InformationClass::V2;
}

#[cfg(test)]
mod tests {
    use super::User;
    use ulb_core::{Definition, InformationClass, Zone};

    #[test]
    fn user_is_intranet_data_of_zone_n() {
        assert_eq!(Definition::of::<User>("users").check(Zone::N), Ok(InformationClass::V2));
    }
}
