//! `cargo xtask central-lists`: a pull request that changes a central list
//! (`central-lists.txt`: the `mod` list of a crate root, the provider list,
//! the route files) changes nothing else but other central lists, new stub
//! files and documentation.
//!
//! Found 2026-12-08: parallel core slices each appended a `pub mod` line to
//! `crates/core/src/lib.rs`; every pair conflicted there, also when rustfmt
//! sorted the lines, because two slices shared the same neighbour. With
//! this rule a new module is declared once, as an empty stub, in a pull
//! request of its own that merges in minutes; the slice then edits only its
//! own files (okf/architecture/patterns/central-lists.md).

/// The contents of `central-lists.txt`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Config {
    /// Pull requests with a lower number are not checked.
    pub since: u64,
    /// The central list files.
    pub lists: Vec<String>,
}

/// One changed file of the pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// `A`, `M`, `D` or `R…` from `git diff --name-status`.
    pub status: String,
    pub path: String,
    /// The text of an added file.
    pub text: Option<String>,
}

/// Reads `central-lists.txt`: `since <n>` once, `list <path>` per line.
///
/// # Errors
/// A line of another form, or no `since` line.
pub fn parse_config(text: &str) -> Result<Config, String> {
    let mut since = None;
    let mut lists = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or_default();
        match line.split_whitespace().collect::<Vec<_>>()[..] {
            [] => {}
            ["since", value] if since.is_none() => {
                since = Some(
                    value
                        .parse()
                        .map_err(|_| format!("line {}: `{value}` is no number", index + 1))?,
                );
            }
            ["list", path] => lists.push(path.to_owned()),
            _ => return Err(format!("line {}: expected `since <n>` or `list <path>`", index + 1)),
        }
    }
    Ok(Config {
        since: since.ok_or("no `since <n>` line")?,
        lists,
    })
}

/// Reads `git diff --name-status` output; the path is the last column.
#[must_use]
pub fn parse_changes(text: &str) -> Vec<Change> {
    text.lines()
        .filter_map(|line| {
            let mut columns = line.split('\t');
            let status = columns.next()?.trim().to_owned();
            let path = columns.next_back()?.trim().to_owned();
            (!status.is_empty() && !path.is_empty()).then_some(Change {
                status,
                path,
                text: None,
            })
        })
        .collect()
}

/// The changes with the text of each added file, read by `read`.
#[must_use]
pub fn with_added_texts(changes: Vec<Change>, read: impl Fn(&str) -> Option<String>) -> Vec<Change> {
    changes
        .into_iter()
        .map(|change| {
            let text = if change.status == "A" { read(&change.path) } else { None };
            Change { text, ..change }
        })
        .collect()
}

/// Whether a Rust source holds only comments and blank lines.
#[must_use]
pub fn is_stub(text: &str) -> bool {
    text.lines()
        .map(str::trim)
        .all(|line| line.is_empty() || line.starts_with("//"))
}

fn is_documentation(path: &str) -> bool {
    path.starts_with("okf/")
        || path.starts_with("changes/")
        || std::path::Path::new(path)
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
}

/// What fails pull request `pr` with these changes.
#[must_use]
pub fn check(config: &Config, pr: u64, changes: &[Change]) -> Vec<String> {
    let central: Vec<&str> = changes
        .iter()
        .map(|change| change.path.as_str())
        .filter(|path| config.lists.iter().any(|list| list == path))
        .collect();
    if pr < config.since || central.is_empty() {
        return Vec::new();
    }
    changes
        .iter()
        .filter(|change| !central.contains(&change.path.as_str()) && !is_documentation(&change.path))
        .filter(|change| !(change.status == "A" && change.text.as_deref().is_some_and(is_stub)))
        .map(|change| {
            format!(
                "{}: this pull request changes the central list {}, so it may only add stub files and \
                 documentation; declare the module in its own pull request first (okf/architecture/patterns/central-lists.md)",
                change.path,
                central.join(", ")
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn change(status: &str, path: &str, text: Option<&str>) -> Change {
        Change {
            status: status.to_owned(),
            path: path.to_owned(),
            text: text.map(str::to_owned),
        }
    }

    fn config() -> Config {
        Config {
            since: 10,
            lists: vec!["crates/core/src/lib.rs".to_owned(), "src/app.rs".to_owned()],
        }
    }

    #[test]
    fn config_is_read() {
        let text = "# c\nsince 138\nlist a.rs # why\n\nlist b.rs\n";
        assert_eq!(
            parse_config(text),
            Ok(Config {
                since: 138,
                lists: vec!["a.rs".to_owned(), "b.rs".to_owned()]
            })
        );
        assert_eq!(parse_config("list a\n"), Err("no `since <n>` line".to_owned()));
        assert!(parse_config("since x\n").unwrap_err().starts_with("line 1"));
        assert!(parse_config("since 1\nsince 2\n").unwrap_err().starts_with("line 2"));
        assert!(parse_config("since 1\nlist a b\n").is_err());
    }

    #[test]
    fn name_status_is_read() {
        let text = "A\tnew.rs\nM\tsrc/app.rs\nR100\told.rs\tnew/place.rs\n\n";
        assert_eq!(
            parse_changes(text),
            vec![
                change("A", "new.rs", None),
                change("M", "src/app.rs", None),
                change("R100", "new/place.rs", None)
            ]
        );
    }

    #[test]
    fn only_added_files_are_read() {
        let changes = vec![change("A", "a.rs", None), change("M", "b.rs", None)];
        let read = with_added_texts(changes, |path| Some(format!("text of {path}")));
        assert_eq!(
            read,
            vec![change("A", "a.rs", Some("text of a.rs")), change("M", "b.rs", None)]
        );
    }

    #[test]
    fn stubs_hold_only_comments() {
        assert!(is_stub("//! Roles: declared, built by issue #9.\n\n"));
        assert!(is_stub(""));
        assert!(!is_stub("//! x\npub fn f() {}\n"));
    }

    #[test]
    fn a_declare_pull_request_passes() {
        let changes = [
            change("M", "crates/core/src/lib.rs", None),
            change("A", "crates/core/src/roles.rs", Some("//! Roles.\n")),
            change("M", "src/app.rs", None),
            change("A", "okf/log/2026-12-08-x.md", None),
            change("M", "README.md", None),
        ];
        assert_eq!(check(&config(), 12, &changes), Vec::<String>::new());
    }

    #[test]
    fn a_slice_that_also_edits_a_central_list_fails() {
        let changes = [
            change("M", "crates/core/src/lib.rs", None),
            change("A", "crates/core/src/roles.rs", Some("pub struct Role;\n")),
            change("M", "crates/core/src/org.rs", None),
        ];
        let problems = check(&config(), 12, &changes);
        assert_eq!(problems.len(), 2);
        assert!(problems[0].starts_with(
            "crates/core/src/roles.rs: this pull request changes the central list crates/core/src/lib.rs"
        ));
        assert!(problems[1].starts_with("crates/core/src/org.rs:"));
    }

    #[test]
    fn old_pull_requests_and_slices_without_a_list_pass() {
        let mixed = [change("M", "src/app.rs", None), change("M", "src/x.rs", None)];
        assert_eq!(check(&config(), 9, &mixed), Vec::<String>::new());
        assert_eq!(check(&config(), 10, &mixed).len(), 1);
        let slice = [change("M", "crates/core/src/org.rs", None)];
        assert_eq!(check(&config(), 12, &slice), Vec::<String>::new());
    }
}
