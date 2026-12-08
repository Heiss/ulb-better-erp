//! Settings of the organisation's identity provider (I9 in
//! okf/architecture/identity.md).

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
