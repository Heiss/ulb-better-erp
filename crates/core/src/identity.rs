//! Account rules of the identity part of the core (GRD-15, RCH-03, TKT-11).
//!
//! The web application stores accounts and runs the sign-in; the rules
//! about who may sign in and who may hold rights in GitLab live here, free
//! of the framework, so that every bundle asks the same functions
//! (`okf/architecture/identity.md`).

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
}

impl AccountKind {
    /// All kinds, in a fixed order.
    pub const ALL: [Self; 3] = [Self::Staff, Self::Stakeholder, Self::Requester];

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
        !matches!(self, Self::Requester)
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

/// The window of a [`Throttle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Window {
    /// One minute.
    Minute,
    /// One hour.
    Hour,
}

/// One limit on failed password sign-ins.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Throttle {
    /// The counter's key.
    pub key: String,
    /// Failed attempts allowed in the window.
    pub max_failures: u32,
    /// The window.
    pub window: Window,
}

/// The limits on failed password sign-ins for one address and client IP.
///
/// * address and IP: 5 a minute, against guessing one password;
/// * IP: 50 a minute, against trying many addresses from one client;
/// * address: 20 an hour, against guessing from many clients.
///
/// The address is compared without case and surrounding spaces, so
/// `A@x` and ` a@x` share their counters.
#[must_use]
pub fn sign_in_throttles(email: &str, ip: &str) -> [Throttle; 3] {
    let email = email.trim().to_lowercase();
    [
        Throttle {
            key: format!("login:pair:{email}|{ip}"),
            max_failures: 5,
            window: Window::Minute,
        },
        Throttle {
            key: format!("login:ip:{ip}"),
            max_failures: 50,
            window: Window::Minute,
        },
        Throttle {
            key: format!("login:email:{email}"),
            max_failures: 20,
            window: Window::Hour,
        },
    ]
}

/// Endpoints of the organisation's identity provider (`OpenID` Connect).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OidcEndpoints {
    /// Authorization endpoint.
    pub authorize: String,
    /// Token endpoint.
    pub token: String,
    /// User info endpoint.
    pub userinfo: String,
}

/// Why the `OpenID` Connect settings cannot be used.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OidcConfigError {
    /// Only some of the three endpoints are set.
    #[error("set all of OIDC_AUTHORIZE_URL, OIDC_TOKEN_URL and OIDC_USERINFO_URL, or none")]
    Incomplete,
    /// An endpoint is not `https://`, and not on the local machine.
    #[error("`{0}` must start with https:// (http:// only for localhost)")]
    Insecure(String),
}

/// Checks the endpoint settings: all three or none; `https://`, except
/// `http://` on the local machine for tests and development.
///
/// # Errors
///
/// Returns the first problem found.
pub fn oidc_endpoints(
    authorize: Option<&str>,
    token: Option<&str>,
    userinfo: Option<&str>,
) -> Result<Option<OidcEndpoints>, OidcConfigError> {
    match (set(authorize), set(token), set(userinfo)) {
        (None, None, None) => Ok(None),
        (Some(authorize), Some(token), Some(userinfo)) => {
            for url in [authorize, token, userinfo] {
                if !is_secure_url(url) {
                    return Err(OidcConfigError::Insecure(url.to_owned()));
                }
            }
            Ok(Some(OidcEndpoints {
                authorize: authorize.to_owned(),
                token: token.to_owned(),
                userinfo: userinfo.to_owned(),
            }))
        }
        _ => Err(OidcConfigError::Incomplete),
    }
}

fn set(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

fn is_secure_url(url: &str) -> bool {
    if url.starts_with("https://") {
        return url.len() > "https://".len();
    }
    let Some(rest) = url.strip_prefix("http://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let host = host.rsplit_once('@').map_or(host, |(_, host)| host);
    let host = if host.starts_with('[') {
        host.split_once(']').map_or(host, |(host, _)| &host[1..])
    } else {
        host.split(':').next().unwrap_or_default()
    };
    matches!(host, "localhost" | "127.0.0.1" | "::1")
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
    }

    #[test]
    fn requesters_never_sign_in() {
        assert!(AccountKind::Staff.can_sign_in());
        assert!(AccountKind::Stakeholder.can_sign_in());
        assert!(!AccountKind::Requester.can_sign_in());
    }

    #[test]
    fn only_staff_may_hold_gitlab_rights() {
        assert!(AccountKind::Staff.may_hold_gitlab_rights());
        assert!(!AccountKind::Stakeholder.may_hold_gitlab_rights());
        assert!(!AccountKind::Requester.may_hold_gitlab_rights());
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
    fn throttles_cover_the_pair_the_ip_and_the_address() {
        let [pair, ip, email] = sign_in_throttles(" A@Example.test ", "10.0.0.1");
        assert_eq!(
            pair,
            Throttle {
                key: "login:pair:a@example.test|10.0.0.1".into(),
                max_failures: 5,
                window: Window::Minute
            }
        );
        assert_eq!(
            ip,
            Throttle {
                key: "login:ip:10.0.0.1".into(),
                max_failures: 50,
                window: Window::Minute
            }
        );
        assert_eq!(
            email,
            Throttle {
                key: "login:email:a@example.test".into(),
                max_failures: 20,
                window: Window::Hour
            }
        );
    }

    #[test]
    fn oidc_is_off_without_endpoints() {
        assert_eq!(oidc_endpoints(None, None, None), Ok(None));
        assert_eq!(oidc_endpoints(Some(" "), Some(""), None), Ok(None));
    }

    #[test]
    fn oidc_needs_all_three_endpoints() {
        let url = Some("https://idp.example.test/a");
        assert_eq!(oidc_endpoints(url, None, None), Err(OidcConfigError::Incomplete));
        assert_eq!(oidc_endpoints(None, url, url), Err(OidcConfigError::Incomplete));
        assert_eq!(oidc_endpoints(url, url, None), Err(OidcConfigError::Incomplete));
    }

    #[test]
    fn oidc_endpoints_are_kept_trimmed() {
        let endpoints = oidc_endpoints(
            Some(" https://idp.example.test/auth "),
            Some("https://idp.example.test/token"),
            Some("https://idp.example.test/userinfo"),
        );
        assert_eq!(
            endpoints,
            Ok(Some(OidcEndpoints {
                authorize: "https://idp.example.test/auth".into(),
                token: "https://idp.example.test/token".into(),
                userinfo: "https://idp.example.test/userinfo".into(),
            }))
        );
    }

    #[test]
    fn oidc_endpoints_must_be_https_except_on_the_local_machine() {
        let ok = "https://idp.example.test/x";
        for local in [
            "http://localhost:8080/auth",
            "http://127.0.0.1/auth",
            "http://[::1]:9000/auth",
            "http://localhost",
        ] {
            assert!(oidc_endpoints(Some(local), Some(ok), Some(ok)).is_ok(), "{local}");
        }
        for bad in [
            "http://idp.example.test/auth",
            "http://localhost.example.test/auth",
            "http://localhost@evil.example.test/auth",
            "http://127.0.0.1.evil.example.test/",
            "ftp://localhost/auth",
            "https://",
            "javascript:alert(1)",
        ] {
            assert_eq!(
                oidc_endpoints(Some(ok), Some(bad), Some(ok)),
                Err(OidcConfigError::Insecure(bad.to_owned())),
                "{bad}"
            );
        }
    }
}
