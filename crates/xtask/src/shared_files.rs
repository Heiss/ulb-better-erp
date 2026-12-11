//! `cargo xtask shared-files`: no file becomes a shared list unnoticed.
//!
//! A file that many independent pull requests edit (a list of all bundles,
//! all commands, all pages) makes them conflict pairwise. Found 2026-12-10:
//! 26 of 66 pairs of open pull requests conflicted, in `okf/log/index.md`,
//! `Cargo.toml`, `okf/architecture/index.md`, `tests/references.rs` and
//! `tests/roles.rs` (#279). The CI job "Merge conflicts" sees such a file
//! only once two open pull requests collide in it; this check sees it from
//! the history: a pull request fails when it edits a file that more than
//! `limit` of the last `window` merges on `main` edited too and it grows the
//! file (more lines added than deleted), unless the file is listed in `shared-files.txt` with a reason. The fix is a pattern that
//! splits the list (okf/architecture/patterns.md); a new line in the file
//! needs the owner (label `owner-review`).

use std::collections::BTreeMap;

/// The contents of `shared-files.txt`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Config {
    /// How many merges on `main` count.
    pub window: usize,
    /// How many of them may edit a file that is not listed.
    pub limit: usize,
    /// Listed paths; a trailing `/` covers a directory.
    pub shared: Vec<String>,
}

impl Config {
    #[must_use]
    pub fn is_shared(&self, path: &str) -> bool {
        self.shared
            .iter()
            .any(|entry| entry == path || (entry.ends_with('/') && path.starts_with(entry.as_str())))
    }
}

/// Reads `shared-files.txt`: `window <n>`, `limit <n>`, `shared <path>`.
///
/// # Errors
/// A line of another form, or a missing `window` or `limit`.
pub fn parse_config(text: &str) -> Result<Config, String> {
    let mut window = None;
    let mut limit = None;
    let mut shared = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or_default();
        let number = |value: &str| {
            value
                .parse::<usize>()
                .map_err(|_| format!("line {}: `{value}` is no number", index + 1))
        };
        match line.split_whitespace().collect::<Vec<_>>()[..] {
            [] => {}
            ["window", value] => window = Some(number(value)?),
            ["limit", value] => limit = Some(number(value)?),
            ["shared", path] => shared.push(path.to_owned()),
            _ => {
                return Err(format!(
                    "line {}: expected `window <n>`, `limit <n>` or `shared <path>`",
                    index + 1
                ));
            }
        }
    }
    Ok(Config {
        window: window.ok_or("no `window <n>` line")?,
        limit: limit.ok_or("no `limit <n>` line")?,
        shared,
    })
}

/// The files each merge edited, newest first, from
/// `git log --first-parent --format='commit %H' --name-status`: a line
/// `commit <sha>` starts a merge, a line `M\t<path>` is an edit. Added, deleted and
/// renamed files are no edits of a shared file.
#[must_use]
pub fn parse_history(text: &str) -> Vec<Vec<String>> {
    let mut merges: Vec<Vec<String>> = Vec::new();
    for line in text.lines() {
        if line.starts_with("commit") {
            merges.push(Vec::new());
        } else if let (Some(edits), Some(path)) = (merges.last_mut(), edited_path(line)) {
            edits.push(path);
        }
    }
    merges
}

/// The paths a `git diff --name-status` output edits (status `M`).
#[must_use]
pub fn parse_edits(text: &str) -> Vec<String> {
    text.lines().filter_map(edited_path).collect()
}

fn edited_path(line: &str) -> Option<String> {
    let (status, path) = line.split_once('\t')?;
    (status.trim() == "M" && !path.trim().is_empty()).then(|| path.trim().to_owned())
}

/// How many lines each file grows, from `git diff --numstat`: added minus
/// deleted. Binary files (`-`) count as no growth.
#[must_use]
pub fn parse_growth(text: &str) -> BTreeMap<String, i64> {
    text.lines()
        .filter_map(|line| {
            let mut columns = line.splitn(3, '\t');
            let added = columns.next()?.trim().parse::<i64>().unwrap_or(0);
            let deleted = columns.next()?.trim().parse::<i64>().unwrap_or(0);
            let path = columns.next()?.trim();
            (!path.is_empty()).then(|| (path.to_owned(), added - deleted))
        })
        .collect()
}

/// How many of the newest `window` merges edited each file.
#[must_use]
pub fn counts(history: &[Vec<String>], window: usize) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for merge in history.iter().take(window) {
        let mut seen: Vec<&String> = merge.iter().collect();
        seen.sort();
        seen.dedup();
        for path in seen {
            *counts.entry(path.clone()).or_insert(0) += 1;
        }
    }
    counts
}

/// What fails a pull request that edits `edits`. With `growth` (lines added
/// minus deleted per file), an edit that does not grow the file passes: a
/// shared list grows, and the pull request that splits one shrinks it.
#[must_use]
pub fn check(
    config: &Config,
    history: &[Vec<String>],
    edits: &[String],
    growth: Option<&BTreeMap<String, i64>>,
) -> Vec<String> {
    let counts = counts(history, config.window);
    let mut problems: Vec<String> = edits
        .iter()
        .filter(|path| !config.is_shared(path))
        .filter(|path| growth.is_none_or(|growth| growth.get(path.as_str()).copied().unwrap_or(1) > 0))
        .filter_map(|path| {
            let before = counts.get(path.as_str()).copied().unwrap_or(0);
            (before + 1 > config.limit).then(|| {
                format!(
                    "{path}: edited by {before} of the last {} merges and by this pull request (limit {}); it is a \
                     shared list that makes pull requests conflict: split it so each feature adds its own file \
                     (okf/architecture/patterns.md), or list it in shared-files.txt with a reason (owner-review)",
                    config.window, config.limit
                )
            })
        })
        .collect();
    problems.dedup();
    problems
}

/// Listed paths the head config adds to the base config; they need the
/// owner (label `owner-review`).
#[must_use]
pub fn new_lines(base: &Config, head: &Config) -> Vec<String> {
    head.shared
        .iter()
        .filter(|path| !base.shared.contains(path))
        .map(|path| format!("shared-files.txt: `shared {path}` is new; only the owner adds lines (label owner-review)"))
        .collect()
}

/// Listed paths that no longer need their line: edited by at most `limit`
/// of the last merges. Reported, never failing.
#[must_use]
pub fn unneeded(config: &Config, history: &[Vec<String>]) -> Vec<String> {
    let counts = counts(history, config.window);
    config
        .shared
        .iter()
        .filter(|entry| {
            let edits: usize = counts
                .iter()
                .filter(|(path, _)| *path == *entry || (entry.ends_with('/') && path.starts_with(entry.as_str())))
                .map(|(_, count)| *count)
                .max()
                .unwrap_or(0);
            edits < config.limit
        })
        .map(|entry| {
            format!(
                "shared {entry} is edited by fewer than {} of the last merges now",
                config.limit
            )
        })
        .collect()
}

#[cfg(test)]
#[path = "shared_files_tests.rs"]
mod tests;
