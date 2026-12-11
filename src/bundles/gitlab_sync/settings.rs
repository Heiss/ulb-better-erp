//! The GitLab settings from the environment (#18): `GITLAB_URL`,
//! `GITLAB_TOKEN_FILE`, `GITLAB_ROOT_GROUP`. Checked by
//! `ulb_bundle_gitlab_sync::settings`; a wrong setting does not stop the
//! start, it shows as `misconfigured` in the health check, so the rest of
//! the platform keeps running while GitLab is set up.

use laravel::config::Section;
use ulb_bundle_gitlab_sync::health::Health;
use ulb_bundle_gitlab_sync::settings::{self, Raw, Settings};

use super::transport::Http;

/// The variables as read from the environment.
#[derive(Debug, Clone, Section)]
pub struct GitLab {
    /// Base URL of the instance.
    #[env("GITLAB_URL")]
    pub url: Option<String>,
    /// Path of the file that holds the access token.
    #[env("GITLAB_TOKEN_FILE")]
    pub token_file: Option<String>,
    /// Full path of the department's group.
    #[env("GITLAB_ROOT_GROUP")]
    pub root_group: Option<String>,
}

impl GitLab {
    /// The checked settings; `production` refuses plain `http://`.
    ///
    /// # Errors
    ///
    /// The problem, as the health check shows it.
    pub fn check(&self, production: bool) -> Result<Option<Settings>, String> {
        settings::check(
            Raw {
                url: self.url.as_deref(),
                token_file: self.token_file.as_deref(),
                root_group: self.root_group.as_deref(),
            },
            production,
        )
    }
}

/// The connection to the configured GitLab: its settings and a transport
/// with the token read just now.
///
/// # Errors
///
/// The health answer that explains why there is none: not configured, or
/// misconfigured (settings or token file).
pub fn connect() -> Result<(Settings, Http), Box<Health>> {
    let config = laravel::config();
    let production = config.app.env.as_str() == "production";
    let settings = match config.section::<GitLab>().check(production) {
        Ok(Some(settings)) => settings,
        Ok(None) => return Err(Box::new(Health::not_configured())),
        Err(problem) => return Err(Box::new(Health::misconfigured(None, problem))),
    };
    let content = std::fs::read_to_string(&settings.token_file).map_err(|error| {
        Box::new(Health::misconfigured(
            Some(&settings),
            format!("`GITLAB_TOKEN_FILE` cannot be read: {}", error.kind()),
        ))
    })?;
    let token =
        settings::parse_token(&content).map_err(|problem| Box::new(Health::misconfigured(Some(&settings), problem)))?;
    let http = Http::new(&settings.url, token);
    Ok((settings, http))
}
