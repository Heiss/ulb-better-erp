//! The GitLab instance of the platform (#18): its URL, the file that holds
//! the access token and the root group, the department's group (GRD-10).
//! The token itself is never a setting: it is read from its file for each
//! call, so a renewed token needs no restart and never shows up in the
//! environment or a log.

/// The checked settings of a configured instance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Base URL of the instance without a trailing `/`, such as
    /// `https://gitlab.example.org` or `https://example.org/gitlab`.
    pub url: String,
    /// Path of the file that holds the access token.
    pub token_file: String,
    /// Full path of the department's group, such as `it` or `ulb/it`.
    pub root_group: String,
}

/// The three variables as read from the environment.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Raw<'a> {
    /// `GITLAB_URL`.
    pub url: Option<&'a str>,
    /// `GITLAB_TOKEN_FILE`.
    pub token_file: Option<&'a str>,
    /// `GITLAB_ROOT_GROUP`.
    pub root_group: Option<&'a str>,
}

fn given(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

/// Checks the settings. `Ok(None)` when none of the three is set: the
/// instance has no GitLab (yet), and the health check says so.
///
/// # Errors
///
/// When only some are set, or one is invalid; `production` refuses plain
/// `http://`, since the token travels in every request.
pub fn check(raw: Raw<'_>, production: bool) -> Result<Option<Settings>, String> {
    let (url, token_file, root_group) = (given(raw.url), given(raw.token_file), given(raw.root_group));
    let (Some(url), Some(token_file), Some(root_group)) = (url, token_file, root_group) else {
        let missing: Vec<&str> = [
            ("GITLAB_URL", url),
            ("GITLAB_TOKEN_FILE", token_file),
            ("GITLAB_ROOT_GROUP", root_group),
        ]
        .into_iter()
        .filter_map(|(name, value)| value.is_none().then_some(name))
        .collect();
        return if missing.len() == 3 {
            Ok(None)
        } else {
            Err(format!(
                "GitLab needs all three settings; missing: {}",
                missing.join(", ")
            ))
        };
    };
    Ok(Some(Settings {
        url: check_url(url, production)?,
        token_file: token_file.to_owned(),
        root_group: check_group_path(root_group)?,
    }))
}

/// The base URL without a trailing `/`.
///
/// # Errors
///
/// When it is no `http(s)://host[/path]` URL, carries credentials, a query
/// or a fragment, or is plain `http://` in production.
pub fn check_url(url: &str, production: bool) -> Result<String, String> {
    let invalid = |why: &str| format!("`GITLAB_URL` {why}: `{url}`");
    let rest = if let Some(rest) = url.strip_prefix("https://") {
        rest
    } else if let Some(rest) = url.strip_prefix("http://") {
        if production {
            return Err(invalid("must use https in production"));
        }
        rest
    } else {
        return Err(invalid("must start with https://"));
    };
    let host = rest.split('/').next().unwrap_or_default();
    if host.is_empty() || host.contains(':') && host.rsplit(':').next().is_some_and(|port| port.parse::<u16>().is_err())
    {
        return Err(invalid("has no valid host"));
    }
    if url.contains(['@', '?', '#']) || url.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return Err(invalid("must not carry credentials, a query or a fragment"));
    }
    Ok(url.trim_end_matches('/').to_owned())
}

/// A GitLab group's full path: segments of letters, digits, `_`, `-` and
/// `.`, each starting with a letter, digit or `_`, joined by `/`.
///
/// # Errors
///
/// When it is not such a path.
pub fn check_group_path(path: &str) -> Result<String, String> {
    let segment_ok = |segment: &str| {
        segment.len() <= 255
            && segment
                .chars()
                .next()
                .is_some_and(|first| first.is_ascii_alphanumeric() || first == '_')
            && segment
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'))
    };
    if path.split('/').all(segment_ok) {
        Ok(path.to_owned())
    } else {
        Err(format!("`GITLAB_ROOT_GROUP` is no GitLab group path: `{path}`"))
    }
}

/// Shortest accepted token: GitLab's tokens have at least 20 characters.
pub const MIN_TOKEN: usize = 20;

/// The token in the content of the token file: the content without one
/// trailing line break. The message never repeats the content.
///
/// # Errors
///
/// When the content is shorter than [`MIN_TOKEN`] or holds a space, a
/// control character or a second line.
pub fn parse_token(content: &str) -> Result<&str, String> {
    let token = content
        .strip_suffix("\r\n")
        .or_else(|| content.strip_suffix('\n'))
        .unwrap_or(content);
    if token.len() >= MIN_TOKEN && token.chars().all(|c| c.is_ascii_graphic()) {
        Ok(token)
    } else {
        Err(format!(
            "`GITLAB_TOKEN_FILE` holds no token: one line of at least {MIN_TOKEN} visible ASCII characters"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn raw<'a>(url: Option<&'a str>, file: Option<&'a str>, group: Option<&'a str>) -> Raw<'a> {
        Raw {
            url,
            token_file: file,
            root_group: group,
        }
    }

    #[test]
    fn no_setting_means_no_gitlab() {
        assert_eq!(check(Raw::default(), true), Ok(None));
        assert_eq!(check(raw(Some(" "), Some(""), None), true), Ok(None));
    }

    #[test]
    fn some_settings_name_the_missing_ones() {
        assert_eq!(
            check(raw(Some("https://git.example.test"), None, Some("it")), false),
            Err("GitLab needs all three settings; missing: GITLAB_TOKEN_FILE".to_owned())
        );
        assert_eq!(
            check(raw(None, Some("/run/secrets/gitlab"), None), false),
            Err("GitLab needs all three settings; missing: GITLAB_URL, GITLAB_ROOT_GROUP".to_owned())
        );
    }

    #[test]
    fn all_three_are_checked_and_trimmed() {
        assert_eq!(
            check(
                raw(
                    Some(" https://git.example.test/gitlab/ "),
                    Some("/run/secrets/gitlab"),
                    Some("ulb/it")
                ),
                true
            ),
            Ok(Some(Settings {
                url: "https://git.example.test/gitlab".to_owned(),
                token_file: "/run/secrets/gitlab".to_owned(),
                root_group: "ulb/it".to_owned(),
            }))
        );
        assert!(check(raw(Some("ftp://x"), Some("/f"), Some("it")), false).is_err());
        assert!(check(raw(Some("https://x"), Some("/f"), Some("it/")), false).is_err());
    }

    #[test]
    fn plain_http_only_outside_production() {
        assert_eq!(
            check_url("http://127.0.0.1:8929", false),
            Ok("http://127.0.0.1:8929".to_owned())
        );
        assert_eq!(check_url("http://gitlab:80/", false), Ok("http://gitlab:80".to_owned()));
        assert!(check_url("http://gitlab", true).is_err_and(|e| e.contains("https in production")));
        assert_eq!(check_url("https://gitlab", true), Ok("https://gitlab".to_owned()));
    }

    #[test]
    fn urls_without_host_or_with_extras_are_refused() {
        for url in [
            "gitlab.example.test",
            "https://",
            "https:///path",
            "https://host:port",
            "https://host:99999",
            "https://user:pw@host",
            "https://host/?a=1",
            "https://host/#x",
            "https://host/a b",
        ] {
            assert!(check_url(url, false).is_err(), "{url}");
        }
        assert_eq!(
            check_url("https://host:8443/", false),
            Ok("https://host:8443".to_owned())
        );
    }

    #[test]
    fn group_paths_follow_gitlab() {
        for ok in ["it", "ulb/it", "_x", "a.b-c_d/e9"] {
            assert_eq!(check_group_path(ok), Ok(ok.to_owned()), "{ok}");
        }
        let long = "a".repeat(256);
        for bad in ["", "/it", "it/", "it//x", "-it", ".it", "it x", "ü", long.as_str()] {
            assert!(check_group_path(bad).is_err(), "{bad}");
        }
        assert_eq!(check_group_path(&"a".repeat(255)).map(|p| p.len()), Ok(255));
    }

    #[test]
    fn the_token_is_one_line_of_visible_characters() {
        let token = "x".repeat(MIN_TOKEN);
        assert_eq!(parse_token(&token), Ok(token.as_str()));
        assert_eq!(parse_token(&format!("{token}\n")), Ok(token.as_str()));
        assert_eq!(parse_token(&format!("{token}\r\n")), Ok(token.as_str()));
        let short = "x".repeat(MIN_TOKEN - 1);
        for bad in [
            String::new(),
            short,
            format!("{token}\n\n"),
            format!("{token} y"),
            format!("{token}\ty"),
        ] {
            let problem = parse_token(&bad).unwrap_err();
            assert!(!problem.contains(&token), "the message never repeats the content");
        }
    }
}
