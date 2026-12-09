//! Account rules (GRD-15, RCH-03, TKT-11): who may sign in and who may hold
//! rights in GitLab. Free of the framework; they move into `ulb-core` once a
//! bundle needs them (okf/architecture/identity.md).

/// What an account is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AccountKind {
    /// A member of a team; may get rights in GitLab groups.
    Staff,
    /// A stakeholder; works only through the platform, never in GitLab
    /// (RCH-03).
    Stakeholder,
    /// Someone who sends requests by mail without signing in (TKT-11).
    Requester,
    /// A machine, such as zone V3 reading zone N (#159): never signs in,
    /// reaches the API with a token and runs `GET` commands only.
    Technical,
}

impl AccountKind {
    /// All kinds, in a fixed order.
    pub const ALL: [Self; 4] = [Self::Staff, Self::Stakeholder, Self::Requester, Self::Technical];

    /// The kind of an account created at its first sign-in through the
    /// identity provider: the one with the fewest rights that can sign in.
    pub const FIRST_SIGN_IN: Self = Self::Stakeholder;

    /// The stored name of the kind.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Staff => "staff",
            Self::Stakeholder => "stakeholder",
            Self::Requester => "requester",
            Self::Technical => "technical",
        }
    }

    /// Reads a stored name. An unknown name is a requester, the kind with
    /// the fewest rights, so that a damaged value never grants more.
    #[must_use]
    pub fn from_stored(name: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|kind| kind.as_str() == name)
            .unwrap_or(Self::Requester)
    }

    /// Reads a name typed by an operator; `None` when it names no kind.
    #[must_use]
    pub fn parse(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == name)
    }

    /// Whether an account of this kind may sign in at all.
    #[must_use]
    pub const fn can_sign_in(self) -> bool {
        !matches!(self, Self::Requester | Self::Technical)
    }

    /// Whether an account of this kind only reads: it runs `GET` commands
    /// only, through REST and MCP alike (#159).
    #[must_use]
    pub const fn read_only(self) -> bool {
        matches!(self, Self::Technical)
    }

    /// Whether an account of this kind may hold rights in GitLab groups.
    /// Only staff may; the platform acts in GitLab for everyone else
    /// (RCH-03).
    #[must_use]
    pub const fn may_hold_gitlab_rights(self) -> bool {
        matches!(self, Self::Staff)
    }
}

/// Why an account may not sign in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum SignInRefusal {
    /// The account's kind never signs in (requesters).
    #[error("accounts of kind `{}` do not sign in", .0.as_str())]
    Kind(AccountKind),
    /// The account is disabled.
    #[error("the account is disabled")]
    Disabled,
}

/// Decides whether an account may sign in, or stay signed in.
///
/// # Errors
///
/// Returns the reason when the account may not.
pub const fn may_sign_in(kind: AccountKind, disabled: bool) -> Result<(), SignInRefusal> {
    if !kind.can_sign_in() {
        return Err(SignInRefusal::Kind(kind));
    }
    if disabled {
        return Err(SignInRefusal::Disabled);
    }
    Ok(())
}

/// The form in which an email address is stored and compared: without
/// surrounding spaces, in lower case.
#[must_use]
pub fn normalize_email(address: &str) -> String {
    address.trim().to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stored_names_round_trip_and_unknown_names_fall_back_to_requester() {
        for kind in AccountKind::ALL {
            assert_eq!(AccountKind::from_stored(kind.as_str()), kind);
            assert_eq!(AccountKind::parse(kind.as_str()), Some(kind));
        }
        assert_eq!(AccountKind::from_stored("admin"), AccountKind::Requester);
        assert_eq!(AccountKind::from_stored("Staff"), AccountKind::Requester);
        assert_eq!(AccountKind::from_stored(""), AccountKind::Requester);
        assert_eq!(AccountKind::parse("admin"), None);
    }

    #[test]
    fn the_names_are_the_stored_values() {
        assert_eq!(AccountKind::Staff.as_str(), "staff");
        assert_eq!(AccountKind::Stakeholder.as_str(), "stakeholder");
        assert_eq!(AccountKind::Requester.as_str(), "requester");
        assert_eq!(AccountKind::Technical.as_str(), "technical");
    }

    #[test]
    fn requesters_never_sign_in() {
        assert!(AccountKind::Staff.can_sign_in());
        assert!(AccountKind::Stakeholder.can_sign_in());
        assert!(!AccountKind::Requester.can_sign_in());
        assert!(!AccountKind::Technical.can_sign_in(), "machines use a token");
    }

    #[test]
    fn only_technical_accounts_are_read_only() {
        let read_only: Vec<_> = AccountKind::ALL.into_iter().filter(|kind| kind.read_only()).collect();
        assert_eq!(read_only, [AccountKind::Technical]);
    }

    #[test]
    fn only_staff_may_hold_gitlab_rights() {
        assert!(AccountKind::Staff.may_hold_gitlab_rights());
        assert!(!AccountKind::Stakeholder.may_hold_gitlab_rights());
        assert!(!AccountKind::Requester.may_hold_gitlab_rights());
        assert!(!AccountKind::Technical.may_hold_gitlab_rights());
    }

    #[test]
    fn a_first_sign_in_gets_the_fewest_rights_that_can_sign_in() {
        let kind = AccountKind::FIRST_SIGN_IN;
        assert!(kind.can_sign_in());
        assert!(!kind.may_hold_gitlab_rights());
    }

    #[test]
    fn sign_in_is_refused_for_requesters_and_disabled_accounts() {
        assert_eq!(may_sign_in(AccountKind::Staff, false), Ok(()));
        assert_eq!(may_sign_in(AccountKind::Stakeholder, false), Ok(()));
        assert_eq!(may_sign_in(AccountKind::Staff, true), Err(SignInRefusal::Disabled));
        assert_eq!(
            may_sign_in(AccountKind::Requester, false),
            Err(SignInRefusal::Kind(AccountKind::Requester))
        );
        assert_eq!(
            may_sign_in(AccountKind::Requester, true),
            Err(SignInRefusal::Kind(AccountKind::Requester))
        );
        assert_eq!(
            SignInRefusal::Kind(AccountKind::Requester).to_string(),
            "accounts of kind `requester` do not sign in"
        );
    }

    #[test]
    fn addresses_are_trimmed_and_lower_cased() {
        assert_eq!(normalize_email("  Erika@Example.TEST \n"), "erika@example.test");
        assert_eq!(normalize_email("a@b.test"), "a@b.test");
    }
}
