//! Checks of the gateway's settings, so that a wrong setting stops the
//! start instead of sending passwords in clear text.

/// How the SMTP connection is protected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Security {
    /// Plain connection upgraded with STARTTLS (port 587); the default.
    StartTls,
    /// TLS from the first byte (port 465).
    Tls,
    /// No TLS: only for a relay on the same host or a local test server.
    Plain,
}

/// A refused setting.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SettingsError {
    #[error("MAIL_GATEWAY_SMTP_SECURITY must be starttls, tls or none, not `{0}`")]
    Security(String),
    #[error("SMTP without TLS sends the password in clear text: only allowed to localhost, not to `{0}`")]
    PlainWithPassword(String),
    #[error("MAIL_GATEWAY_EWS_URL must be an https:// URL (http:// only to localhost), not `{0}`")]
    EwsUrl(String),
}

impl Security {
    /// The setting's value.
    ///
    /// # Errors
    ///
    /// [`SettingsError::Security`] for anything but `starttls`, `tls`, `none`.
    pub fn parse(text: &str) -> Result<Self, SettingsError> {
        match text.trim().to_ascii_lowercase().as_str() {
            "starttls" => Ok(Self::StartTls),
            "tls" => Ok(Self::Tls),
            "none" => Ok(Self::Plain),
            _ => Err(SettingsError::Security(text.to_owned())),
        }
    }
}

/// Whether `host` is this machine.
#[must_use]
pub fn is_loopback(host: &str) -> bool {
    let host = host.trim().trim_start_matches('[').trim_end_matches(']');
    host.eq_ignore_ascii_case("localhost") || host.parse::<std::net::IpAddr>().is_ok_and(|ip| ip.is_loopback())
}

/// Checks the SMTP settings.
///
/// # Errors
///
/// [`SettingsError::PlainWithPassword`] for a login without TLS to
/// another host.
pub fn check_smtp(host: &str, security: Security, has_login: bool) -> Result<(), SettingsError> {
    if security == Security::Plain && has_login && !is_loopback(host) {
        return Err(SettingsError::PlainWithPassword(host.to_owned()));
    }
    Ok(())
}

/// Checks the EWS endpoint: `https://`, or `http://` to this machine
/// (a local test server).
///
/// # Errors
///
/// [`SettingsError::EwsUrl`].
pub fn check_ews_url(url: &str) -> Result<(), SettingsError> {
    let refused = || SettingsError::EwsUrl(url.to_owned());
    if let Some(rest) = url.strip_prefix("https://") {
        return if rest.is_empty() || rest.starts_with('/') {
            Err(refused())
        } else {
            Ok(())
        };
    }
    let rest = url.strip_prefix("http://").ok_or_else(refused)?;
    let authority = rest.split('/').next().unwrap_or_default();
    if authority.contains('@') {
        return Err(refused());
    }
    let host = match authority.rsplit_once(':') {
        Some((host, port)) if port.chars().all(|c| c.is_ascii_digit()) => host,
        _ => authority,
    };
    if is_loopback(host) { Ok(()) } else { Err(refused()) }
}

#[cfg(test)]
#[path = "settings_tests.rs"]
mod tests;
