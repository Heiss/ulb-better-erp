//! The pure part of `cargo xtask conflicts`: the configuration, the reading of
//! `git merge-tree` output and the rule that fails a pull request.
//!
//! Rule (okf/ops/merge-conflicts.md): a pull request fails when it conflicts
//! with an older open pull request that is ready for review, in a file that is
//! not a listed hotspot. The older one keeps its place, the newer one adapts,
//! so two pull requests never block each other. Everything else is reported.

use std::collections::BTreeMap;
use std::fmt::Write as _;

/// One open pull request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pr {
    pub number: u64,
    /// Creation time as ISO 8601 in UTC, so it sorts as text.
    pub created_at: String,
    pub draft: bool,
}

/// Two pull requests that conflict, with the conflicting files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conflict {
    pub a: u64,
    pub b: u64,
    pub files: Vec<String>,
}

/// The contents of `merge-conflicts.txt`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Config {
    /// Ratchet of conflicting pairs across all open pull requests.
    pub max_pairs: usize,
    /// Paths (a trailing `/` covers a directory) whose conflicts only count.
    pub hotspots: Vec<String>,
}

impl Config {
    /// Whether `file` is a listed hotspot.
    #[must_use]
    pub fn is_hotspot(&self, file: &str) -> bool {
        self.hotspots.iter().any(|spot| covers(spot, file))
    }
}

/// Whether hotspot `spot` covers `file`.
fn covers(spot: &str, file: &str) -> bool {
    file == spot || spot.ends_with('/') && file.starts_with(spot)
}

/// Reads `merge-conflicts.txt`: `max-pairs <n>` once, `hotspot <path>` per
/// line; `#` starts a comment.
///
/// # Errors
/// A line of another form, or no `max-pairs` line.
pub fn parse_config(text: &str) -> Result<Config, String> {
    let mut max_pairs = None;
    let mut hotspots = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let line = raw.split('#').next().unwrap_or_default().trim();
        let mut words = line.split_whitespace();
        match (words.next(), words.next(), words.next()) {
            (None, _, _) => {}
            (Some("max-pairs"), Some(value), None) if max_pairs.is_none() => {
                max_pairs = Some(
                    value
                        .parse()
                        .map_err(|_| format!("line {}: `{value}` is no count", index + 1))?,
                );
            }
            (Some("hotspot"), Some(path), None) => hotspots.push(path.to_owned()),
            _ => {
                return Err(format!(
                    "line {}: expected `max-pairs <n>` or `hotspot <path>`",
                    index + 1
                ));
            }
        }
    }
    let max_pairs = max_pairs.ok_or("no `max-pairs <n>` line")?;
    Ok(Config { max_pairs, hotspots })
}

/// The conflicting files that both pull requests edit in their own diff. A
/// file that only one of them carries from a newer `main` (a merge of `main`
/// into its branch) is the other one's conflict with `main`, not with it.
#[must_use]
pub fn own_edits(files: Vec<String>, first: &[String], second: &[String]) -> Vec<String> {
    files
        .into_iter()
        .filter(|file| first.contains(file) && second.contains(file))
        .collect()
}

/// The conflicting files from `git merge-tree --write-tree --name-only
/// --no-messages`: the first line is the tree, each further line a file.
#[must_use]
pub fn conflicted_files(output: &str) -> Vec<String> {
    let mut files: Vec<String> = output
        .lines()
        .skip(1)
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_owned)
        .collect();
    files.sort();
    files.dedup();
    files
}

/// Whether `a` was opened before `b` (ties by number).
fn is_older(a: &Pr, b: &Pr) -> bool {
    (a.created_at.as_str(), a.number) < (b.created_at.as_str(), b.number)
}

/// The findings that fail pull request `focus`.
#[must_use]
pub fn failures(focus: u64, prs: &[Pr], conflicts: &[Conflict], config: &Config) -> Vec<String> {
    let Some(me) = prs.iter().find(|pr| pr.number == focus) else {
        return Vec::new();
    };
    let mut problems = Vec::new();
    for conflict in conflicts {
        let other = match (conflict.a == focus, conflict.b == focus) {
            (true, _) => conflict.b,
            (_, true) => conflict.a,
            _ => continue,
        };
        let Some(older) = prs
            .iter()
            .find(|pr| pr.number == other && !pr.draft && is_older(pr, me))
        else {
            continue;
        };
        for file in conflict.files.iter().filter(|file| !config.is_hotspot(file)) {
            problems.push(format!(
                "#{focus} conflicts with the older #{} in {file}: merge after it, or remove the shared edit with a \
                 pattern (okf/architecture/patterns.md)",
                older.number
            ));
        }
    }
    problems
}

/// How often each file conflicts, most often first.
#[must_use]
pub fn file_counts(conflicts: &[Conflict]) -> Vec<(String, usize)> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for file in conflicts.iter().flat_map(|conflict| &conflict.files) {
        *counts.entry(file).or_default() += 1;
    }
    let mut sorted: Vec<(String, usize)> = counts.into_iter().map(|(file, n)| (file.to_owned(), n)).collect();
    sorted.sort_by(|x, y| y.1.cmp(&x.1).then_with(|| x.0.cmp(&y.0)));
    sorted
}

/// Notes on the ratchet and on hotspots that no longer conflict.
#[must_use]
pub fn notes(conflicts: &[Conflict], config: &Config) -> Vec<String> {
    let mut notes = Vec::new();
    let pairs = conflicts.len();
    if pairs > config.max_pairs {
        notes.push(format!(
            "{pairs} conflicting pairs, above max-pairs {}: find the shared file below and apply a pattern",
            config.max_pairs
        ));
    } else if pairs < config.max_pairs {
        notes.push(format!("{pairs} conflicting pairs: max-pairs can go down to {pairs}"));
    }
    for spot in &config.hotspots {
        if !conflicts.iter().flat_map(|c| &c.files).any(|file| covers(spot, file)) {
            notes.push(format!("hotspot {spot} conflicts nowhere now"));
        }
    }
    notes
}

/// The Markdown report for the job summary.
#[must_use]
pub fn render(prs: &[Pr], conflicts: &[Conflict], config: &Config, problems: &[String]) -> String {
    let n = prs.len();
    let mut out = format!(
        "## Merge conflicts between open pull requests\n\n{} of {} pairs conflict (max-pairs {}); optimum 0.\n\n",
        conflicts.len(),
        n * n.saturating_sub(1) / 2,
        config.max_pairs
    );
    if !conflicts.is_empty() {
        out.push_str("| Pair | Files |\n|---|---|\n");
        for c in conflicts {
            let _ = writeln!(out, "| #{} × #{} | {} |", c.a, c.b, c.files.join(", "));
        }
        out.push_str("\n| File | Pairs | Hotspot |\n|---|---|---|\n");
        for (file, count) in file_counts(conflicts) {
            let spot = if config.is_hotspot(&file) { "yes" } else { "" };
            let _ = writeln!(out, "| {file} | {count} | {spot} |");
        }
        out.push('\n');
    }
    for line in notes(conflicts, config).iter().chain(problems) {
        let _ = writeln!(out, "- {line}");
    }
    out
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
