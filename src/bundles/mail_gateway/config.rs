//! The gateway's settings (`okf/architecture/mail-gateway.md`). Nothing is
//! required: without `MAIL_GATEWAY_SMTP_HOST` the platform sends no mail
//! (entries wait in the outbox and the operator sees why), without
//! `MAIL_GATEWAY_EWS_URL` it reads no mailbox. A password can come from a
//! file (`*_PASSWORD_FILE`, a Compose secret), which wins over the variable.

use laravel::config::Section;
use ulb_bundle_mail_gateway::address::{Address, AddressError};
use ulb_bundle_mail_gateway::settings::{self, Security, SettingsError};

/// The settings as read from the environment.
#[derive(Debug, Clone, Section)]
pub struct MailGateway {
    /// Sender of every mail, such as `service@ulb.example`.
    #[env("MAIL_GATEWAY_FROM")]
    pub from: Option<String>,
    /// Display name of the sender.
    #[env("MAIL_GATEWAY_FROM_NAME")]
    pub from_name: Option<String>,
    #[env("MAIL_GATEWAY_SMTP_HOST")]
    pub smtp_host: Option<String>,
    #[env("MAIL_GATEWAY_SMTP_PORT", default = 587)]
    pub smtp_port: u16,
    /// `starttls` (default), `tls` or `none`.
    #[env("MAIL_GATEWAY_SMTP_SECURITY", default = "starttls")]
    pub smtp_security: String,
    #[env("MAIL_GATEWAY_SMTP_USERNAME")]
    pub smtp_username: Option<String>,
    #[env("MAIL_GATEWAY_SMTP_PASSWORD")]
    pub smtp_password: Option<String>,
    #[env("MAIL_GATEWAY_SMTP_PASSWORD_FILE")]
    pub smtp_password_file: Option<String>,
    /// Seconds an SMTP conversation may take.
    #[env("MAIL_GATEWAY_SMTP_TIMEOUT", default = 30)]
    pub smtp_timeout: u64,
    /// The EWS endpoint, such as `https://exchange.ulb.example/EWS/Exchange.asmx`.
    #[env("MAIL_GATEWAY_EWS_URL")]
    pub ews_url: Option<String>,
    #[env("MAIL_GATEWAY_EWS_USERNAME")]
    pub ews_username: Option<String>,
    #[env("MAIL_GATEWAY_EWS_PASSWORD")]
    pub ews_password: Option<String>,
    #[env("MAIL_GATEWAY_EWS_PASSWORD_FILE")]
    pub ews_password_file: Option<String>,
    /// The function mailboxes to read, comma-separated.
    #[env("MAIL_GATEWAY_MAILBOXES", separator = ",")]
    pub mailboxes: Vec<String>,
    /// The function account whose calendar gets the platform's
    /// appointments (#42), such as `termine@ulb.example`.
    #[env("MAIL_GATEWAY_CALENDAR")]
    pub calendar: Option<String>,
}

/// A setting that keeps the gateway from working.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ConfigError {
    #[error("{0} is not set")]
    Missing(&'static str),
    #[error("{0}: {1}")]
    Address(&'static str, AddressError),
    #[error(transparent)]
    Setting(#[from] SettingsError),
    #[error("{0} cannot be read: {1}")]
    File(&'static str, String),
}

/// Where and how to send.
#[derive(Debug, Clone)]
pub struct Smtp {
    pub host: String,
    pub port: u16,
    pub security: Security,
    pub login: Option<(String, String)>,
    pub timeout: u64,
    pub from: Address,
    pub from_name: Option<String>,
}

/// Where and how to read.
#[derive(Debug, Clone)]
pub struct Ews {
    pub url: String,
    pub login: Option<(String, String)>,
    pub mailboxes: Vec<Address>,
}

/// Where to write appointments: the endpoint and the function account.
#[derive(Debug, Clone)]
pub struct Calendar {
    pub url: String,
    pub login: Option<(String, String)>,
    pub mailbox: Address,
}

impl Calendar {
    /// The endpoint part, for [`super::ews::call`].
    #[must_use]
    pub fn endpoint(&self) -> Ews {
        Ews {
            url: self.url.clone(),
            login: self.login.clone(),
            mailboxes: vec![self.mailbox.clone()],
        }
    }
}

fn filled(value: Option<&String>) -> Option<&str> {
    value.map(|text| text.trim()).filter(|text| !text.is_empty())
}

/// The password from the file (first line) or else the variable.
fn password(
    file_var: &'static str,
    file: Option<&String>,
    value: Option<&String>,
) -> Result<Option<String>, ConfigError> {
    match filled(file) {
        Some(path) => std::fs::read_to_string(path)
            .map(|text| Some(text.lines().next().unwrap_or_default().to_owned()))
            .map_err(|error| ConfigError::File(file_var, error.to_string())),
        None => Ok(value.cloned()),
    }
}

fn login(
    username: Option<&String>,
    file_var: &'static str,
    file: Option<&String>,
    value: Option<&String>,
) -> Result<Option<(String, String)>, ConfigError> {
    match filled(username) {
        Some(user) => Ok(Some((
            user.to_owned(),
            password(file_var, file, value)?.unwrap_or_default(),
        ))),
        None => Ok(None),
    }
}

impl MailGateway {
    /// The platform's own addresses: the sender and every function
    /// mailbox (mail from them is the platform's own mail come back).
    #[must_use]
    pub fn own_addresses(&self) -> Vec<Address> {
        let from = filled(self.from.as_ref()).and_then(|text| Address::parse(text).ok());
        from.into_iter()
            .chain(self.mailboxes.iter().filter_map(|text| Address::parse(text).ok()))
            .collect()
    }

    /// The checked SMTP settings.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] when a setting is missing or wrong.
    pub fn smtp(&self) -> Result<Smtp, ConfigError> {
        let host = filled(self.smtp_host.as_ref()).ok_or(ConfigError::Missing("MAIL_GATEWAY_SMTP_HOST"))?;
        let from = filled(self.from.as_ref()).ok_or(ConfigError::Missing("MAIL_GATEWAY_FROM"))?;
        let from = Address::parse(from).map_err(|error| ConfigError::Address("MAIL_GATEWAY_FROM", error))?;
        let security = Security::parse(&self.smtp_security)?;
        let login = login(
            self.smtp_username.as_ref(),
            "MAIL_GATEWAY_SMTP_PASSWORD_FILE",
            self.smtp_password_file.as_ref(),
            self.smtp_password.as_ref(),
        )?;
        settings::check_smtp(host, security, login.is_some())?;
        Ok(Smtp {
            host: host.to_owned(),
            port: self.smtp_port,
            security,
            login,
            timeout: self.smtp_timeout.clamp(1, 120),
            from,
            from_name: self
                .from_name
                .as_deref()
                .and_then(ulb_bundle_mail_gateway::address::clean_name),
        })
    }

    fn ews_login(&self) -> Result<Option<(String, String)>, ConfigError> {
        login(
            self.ews_username.as_ref(),
            "MAIL_GATEWAY_EWS_PASSWORD_FILE",
            self.ews_password_file.as_ref(),
            self.ews_password.as_ref(),
        )
    }

    /// The checked calendar settings: the EWS endpoint and its login, and
    /// the function account.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] when a setting is missing or wrong.
    pub fn calendar(&self) -> Result<Calendar, ConfigError> {
        let url = filled(self.ews_url.as_ref()).ok_or(ConfigError::Missing("MAIL_GATEWAY_EWS_URL"))?;
        settings::check_ews_url(url)?;
        let mailbox = filled(self.calendar.as_ref()).ok_or(ConfigError::Missing("MAIL_GATEWAY_CALENDAR"))?;
        let mailbox = Address::parse(mailbox).map_err(|error| ConfigError::Address("MAIL_GATEWAY_CALENDAR", error))?;
        Ok(Calendar {
            url: url.to_owned(),
            login: self.ews_login()?,
            mailbox,
        })
    }

    /// The checked EWS settings; `Ok(None)` when no endpoint is set.
    ///
    /// # Errors
    ///
    /// A [`ConfigError`] when a setting is wrong.
    pub fn ews(&self) -> Result<Option<Ews>, ConfigError> {
        let Some(url) = filled(self.ews_url.as_ref()) else {
            return Ok(None);
        };
        settings::check_ews_url(url)?;
        let mailboxes = self
            .mailboxes
            .iter()
            .filter(|text| !text.trim().is_empty())
            .map(|text| Address::parse(text).map_err(|error| ConfigError::Address("MAIL_GATEWAY_MAILBOXES", error)))
            .collect::<Result<Vec<_>, _>>()?;
        if mailboxes.is_empty() {
            return Err(ConfigError::Missing("MAIL_GATEWAY_MAILBOXES"));
        }
        Ok(Some(Ews {
            url: url.to_owned(),
            login: self.ews_login()?,
            mailboxes,
        }))
    }
}

/// The settings of the running application.
#[must_use]
pub fn settings() -> MailGateway {
    laravel::config().section::<MailGateway>().clone()
}

#[cfg(test)]
#[path = "config_tests.rs"]
mod tests;
