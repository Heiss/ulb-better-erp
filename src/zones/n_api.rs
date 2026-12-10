//! Zone V3's client for zone N's API (#159, design point 3 of
//! `okf/architecture/zones.md`): `GET` below `/api/` of N's API address
//! (`ZONE_N_API_URL`, else `ZONE_N_URL`, #213) with the read-only token from `ZONE_N_API_TOKEN_FILE`, nothing else. Zone N has
//! no client: it never calls zone V3.

use laravel::http::client::{self, reqwest};
use serde_json::Value;
use ulb_core::Zone;
use ulb_core::zone::ZoneSettings;
use ulb_core::zone::reader::{api_url, host_header, is_token};

use super::settings;

/// Reads the token from `path`: the file's content without one trailing
/// line break, in the form zone N issues.
///
/// # Errors
///
/// When the file cannot be read or holds no token.
pub fn read_token(path: &str) -> Result<String, String> {
    let content = std::fs::read_to_string(path)
        .map_err(|error| format!("`ZONE_N_API_TOKEN_FILE`: cannot read `{path}`: {error}"))?;
    let token = content
        .strip_suffix("\r\n")
        .or_else(|| content.strip_suffix('\n'))
        .unwrap_or(&content);
    if is_token(token) {
        Ok(token.to_owned())
    } else {
        Err(format!(
            "`ZONE_N_API_TOKEN_FILE`: `{path}` holds no token of zone N (`zone:reader-token` there)"
        ))
    }
}

/// Checks at the start that zone V3 holds a readable token; zone N holds
/// none (`check_settings` refuses the variable there).
///
/// # Errors
///
/// The problem; the start stops.
pub fn check_token_file(settings: &ZoneSettings) -> Result<(), String> {
    match (settings.zone, settings.n_api_token_file.as_deref()) {
        (Zone::N, _) => Ok(()),
        (Zone::V3, Some(path)) => read_token(path).map(|_| ()),
        (Zone::V3, None) => Err("zone V3 needs `ZONE_N_API_TOKEN_FILE`".to_owned()),
    }
}

/// `GET {N's API address}{path}` with `query`, as the read-only account; the
/// token is read for each call, so a renewed file needs no restart. A
/// redirect is not followed and counts as a failure.
///
/// The path and `query` reach zone N and its access logs: never put V3
/// data in them, only keys of N's own data (design point 3, "V3 data never
/// leaves the V3 zone").
///
/// # Errors
///
/// `500` in zone N, for a path outside `/api/` or an unreadable token;
/// `502` when zone N cannot be reached, redirects or does not answer with
/// success.
pub async fn get(path: &str, query: &[(&str, &str)]) -> laravel::Result<Value> {
    let settings = settings()?;
    let (Zone::V3, Some(base), Some(n_url), Some(file)) = (
        settings.zone,
        &settings.n_api_url,
        &settings.n_url,
        &settings.n_api_token_file,
    ) else {
        return Err(laravel::abort_with(500, "only zone V3 reads zone N's API"));
    };
    let url = api_url(base, path).map_err(|error| laravel::abort_with(500, error.to_string()))?;
    let token = read_token(file).map_err(|problem| laravel::abort_with(500, problem))?;
    // No redirect is followed: one would carry the token to another path
    // of N, outside `/api/` (review of #159).
    let response = client::get(url)
        .configure_transport(|transport| transport.redirect(reqwest::redirect::Policy::none()))
        .token(token)
        // N's own name, also at the internal address (#213): N trusts only
        // the host of its APP_URL.
        .header("host", host_header(n_url))
        .header("accept", "application/json")
        .query(query)
        .await
        .map_err(|error| laravel::abort_with(502, format!("zone N: {error}")))?;
    if !response.successful() {
        return Err(laravel::abort_with(
            502,
            format!("zone N answered {} for {path}", response.status()),
        ));
    }
    response
        .json::<Value>()
        .map_err(|error| laravel::abort_with(502, format!("zone N: {error}")))
}

#[cfg(test)]
mod tests {
    use super::{check_token_file, read_token};
    use ulb_core::Zone;
    use ulb_core::zone::{IpRanges, ZoneSettings};

    const TOKEN: &str = "abcdefghijklmnopqrstuvwxABCDEFGHIJKLMNOPQRSTUVWX";

    fn file(name: &str, content: &str) -> String {
        let path = std::env::temp_dir().join(format!("ulb-n-api-{}-{name}", std::process::id()));
        std::fs::write(&path, content).expect("write");
        path.to_string_lossy().into_owned()
    }

    fn v3(file: Option<String>) -> ZoneSettings {
        ZoneSettings {
            zone: Zone::V3,
            allowed: IpRanges::default(),
            n_url: Some("https://n.example.test".into()),
            n_api_url: Some("https://n.example.test".into()),
            n_api_token_file: file,
            v3_url: None,
            proxies: Vec::new(),
        }
    }

    #[test]
    fn the_token_file_holds_one_token_and_maybe_a_line_break() {
        assert_eq!(read_token(&file("plain", TOKEN)), Ok(TOKEN.into()));
        assert_eq!(read_token(&file("lf", &format!("{TOKEN}\n"))), Ok(TOKEN.into()));
        assert_eq!(read_token(&file("crlf", &format!("{TOKEN}\r\n"))), Ok(TOKEN.into()));
        let two = file("two", &format!("{TOKEN}\n\n"));
        assert!(read_token(&two).is_err_and(|problem| problem.contains("holds no token")));
        assert!(read_token(&file("empty", "")).is_err());
        assert!(read_token("/nonexistent/ulb-token").is_err_and(|problem| problem.contains("cannot read")));
    }

    #[test]
    fn zone_v3_does_not_start_without_a_readable_token() {
        assert_eq!(check_token_file(&v3(Some(file("ok", TOKEN)))), Ok(()));
        assert!(check_token_file(&v3(Some("/nonexistent/ulb-token".into()))).is_err());
        assert!(check_token_file(&v3(None)).is_err());
        let n = ZoneSettings {
            zone: Zone::N,
            n_url: None,
            n_api_url: None,
            ..v3(None)
        };
        assert_eq!(check_token_file(&n), Ok(()));
    }

    /// The client sends `GET` only (#159): no other request builder of the
    /// HTTP client appears in this file's code.
    #[test]
    fn the_client_only_sends_get() {
        let source = include_str!("n_api.rs");
        let code = &source[..source.find("#[cfg(test)]").unwrap_or(source.len())];
        for builder in ["post(", "put(", "patch(", "delete(", "head(", "request(", "Client::"] {
            assert!(
                !code.contains(&format!("client::{builder}")) && !code.contains(&format!(".{builder}")),
                "zone V3's client must not use `{builder}`"
            );
        }
        assert_eq!(code.matches("client::get(").count(), 1);
    }
}
