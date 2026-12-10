//! Generated `index.md` files of the OKF bundle (okf/ops/okf-index.md).
//!
//! Every directory below `okf/` gets an `index.md` with a fixed text: how
//! to list its pages, and a line per subdirectory. It names no page, so a
//! pull request that adds a page never edits an index and two of them never
//! conflict there. Found 2026-12-10: one line per page made every index a
//! shared list (#259 for the log, #279 for the others; owner decision
//! 2026-12-10). The pages' front matter is still read, so a page without
//! `title` or `description` fails. The bundle root `okf/index.md` stays
//! hand-written; it must link every top-level page and every directory
//! index, so nothing is unreachable.

use std::collections::{BTreeMap, BTreeSet};

use crate::frontmatter;

/// Root of the bundle.
const ROOT: &str = "okf/";

/// The log directory: its pages are entries without title (#259).
const LOG: &str = "log";

/// The fixed body of `okf/log/index.md`.
const LOG_INDEX: &str = "One file per change: `okf/log/<date>-<short-name>.md`, front matter with \
`type: log-entry`, `date` and `kind`. The files sort by name, which is by date; \
list them with `ls okf/log` or `git log -- okf/log`. This index names no entry, so \
a new entry never edits it and two pull requests with entries never conflict here \
(okf/ops/okf-index.md).";

/// The fixed body of every other directory index; `{dir}` is the path below `okf/`.
const PAGES_INDEX: &str = "Every page here has front matter with `title` and `description`. List them \
with `grep -H -m1 '^description:' okf/{dir}/*.md`, or browse the directory. This index names no \
page, so a new page never edits it and two pull requests with pages never conflict here \
(okf/ops/okf-index.md).";

/// The `index.md` files that differ from what the pages say: path and the
/// expected content. `files` are path and text of every tracked file below
/// `okf/` (others are ignored).
///
/// # Errors
///
/// Every page without `title` or `description`, and every top-level page or
/// directory the root index does not link.
#[expect(
    clippy::case_sensitive_file_extension_comparisons,
    reason = "the convention is lower-case .md"
)]
pub fn stale(files: &[(String, String)]) -> Result<Vec<(String, String)>, Vec<String>> {
    let present: BTreeMap<&str, &str> = files
        .iter()
        .filter(|(path, _)| path.starts_with(ROOT) && path.ends_with(".md"))
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let root = present.get("okf/index.md").copied().unwrap_or("");
    let mut problems = Vec::new();
    let mut dirs: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut top = BTreeSet::new();
    for (path, text) in &present {
        let rel = &path[ROOT.len()..];
        let (dir, name) = rel.rsplit_once('/').unwrap_or(("", rel));
        if name == "index.md" {
            continue;
        }
        if dir.is_empty() {
            top.insert(format!("/{rel}"));
            continue;
        }
        register_parents(&mut dirs, dir);
        if let Err(problem) = check_page(dir, text) {
            problems.push(format!("{path}: {problem}"));
        }
    }
    let first_level = dirs
        .keys()
        .filter(|dir| !dir.contains('/'))
        .map(|dir| format!("/{dir}/index.md"));
    for target in top.into_iter().chain(first_level) {
        if !root.contains(&format!("]({target})")) {
            problems.push(format!("okf/index.md: links no ({target}); add a line for it"));
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    Ok(dirs
        .iter()
        .map(|(dir, entries)| {
            (
                format!("{ROOT}{dir}/index.md"),
                render(dir, &heading(dir, root), entries),
            )
        })
        .filter(|(path, expected)| present.get(path.as_str()) != Some(&expected.as_str()))
        .collect())
}

/// Writes the stale indexes with `write` when `mode` is `--write`; any other
/// mode (the check in CI) fails with one line per stale index.
///
/// # Errors
///
/// In check mode every stale index; in write mode every failed write.
pub fn apply(
    mode: Option<&str>,
    stale: &[(String, String)],
    write: impl Fn(&str, &str) -> Result<(), String>,
) -> Result<(), Vec<String>> {
    let problems: Vec<String> = if mode == Some("--write") {
        stale
            .iter()
            .filter_map(|(path, text)| write(path, text).err())
            .collect()
    } else {
        stale
            .iter()
            .map(|(path, _)| format!("{path}: not generated from the pages; run cargo xtask okf-index <files> --write"))
            .collect()
    };
    problems.is_empty().then_some(()).ok_or(problems)
}

/// Adds `dir` and every parent directory, and links each subdirectory from
/// its parent's index.
fn register_parents(dirs: &mut BTreeMap<String, Vec<String>>, dir: &str) {
    dirs.entry(dir.to_owned()).or_default();
    if let Some((parent, name)) = dir.rsplit_once('/') {
        let line = format!("* [{}](/{dir}/index.md) - the pages in {dir}/", capitalize(name));
        let entries = dirs.entry(parent.to_owned()).or_default();
        if !entries.contains(&line) {
            entries.push(line);
        }
        register_parents(dirs, parent);
    }
}

/// Whether the page's front matter is valid: parsed for every page, and
/// with `title` and `description` outside the log.
fn check_page(dir: &str, text: &str) -> Result<(), String> {
    let doc = frontmatter::parse(text)?;
    if dir == LOG {
        return Ok(());
    }
    for key in ["title", "description"] {
        doc.fields
            .get(key)
            .map(|value| value.trim_matches(['"', '\'']))
            .filter(|value| !value.is_empty())
            .ok_or(format!("front matter has no {key}"))?;
    }
    Ok(())
}

/// The heading of a directory index: the link text the root index gives the
/// directory, otherwise its capitalized name.
fn heading(dir: &str, root: &str) -> String {
    let target = format!("](/{dir}/index.md)");
    root.lines()
        .find_map(|line| {
            let end = line.find(&target)?;
            let start = line[..end].rfind('[')? + 1;
            Some(line[start..end].to_owned())
        })
        .unwrap_or_else(|| capitalize(dir.rsplit('/').next().unwrap_or(dir)))
}

/// `ai-control` becomes `Ai control`.
fn capitalize(name: &str) -> String {
    let spaced = name.replace('-', " ");
    let mut chars = spaced.chars();
    chars
        .next()
        .map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// The content of a directory index: a note that it is generated, the
/// heading, the fixed text and a line per subdirectory, sorted.
fn render(dir: &str, heading: &str, subdirectories: &[String]) -> String {
    let body = if dir == LOG {
        LOG_INDEX.to_owned()
    } else {
        PAGES_INDEX.replace("{dir}", dir)
    };
    let mut sorted = subdirectories.to_vec();
    sorted.sort();
    let list = if sorted.is_empty() {
        String::new()
    } else {
        format!("\n\n{}", sorted.join("\n"))
    };
    format!("<!-- Generated by cargo xtask okf-index; do not edit. -->\n\n# {heading}\n\n{body}{list}\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, text: &str) -> (String, String) {
        (path.to_owned(), text.to_owned())
    }

    fn page(title: &str, description: &str) -> String {
        format!("---\ntype: Architecture\ntitle: {title}\ndescription: {description}\n---\n\nBody.\n")
    }

    const ROOT_INDEX: &str = "# Overview\n\n* [Overview](/overview.md) - x\n* [Architecture of it](/architecture/index.md) - y\n* [Log](/log/index.md) - z\n";

    fn bundle() -> Vec<(String, String)> {
        vec![
            file("okf/index.md", ROOT_INDEX),
            file("okf/overview.md", &page("Overview", "legend")),
            file("okf/architecture/outbox.md", &page("Outbox", "side effects")),
            file("okf/architecture/event-log.md", &page("Event log", "history")),
            file(
                "okf/architecture/patterns/central-lists.md",
                &page("\"Central lists\"", "stay alone"),
            ),
            file(
                "okf/log/2026-12-08-a.md",
                "---\ntype: log-entry\n---\n\nFirst   line\nwraps here. Second sentence.\n",
            ),
            file("README.md", "not okf"),
        ]
    }

    #[test]
    fn generates_sorted_indexes_with_parents_and_subdirectories() {
        let stale = stale(&bundle()).unwrap();
        let paths: Vec<&str> = stale.iter().map(|(path, _)| path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "okf/architecture/index.md",
                "okf/architecture/patterns/index.md",
                "okf/log/index.md"
            ]
        );
        assert_eq!(
            stale[0].1,
            "<!-- Generated by cargo xtask okf-index; do not edit. -->\n\n\
             # Architecture of it\n\n\
             Every page here has front matter with `title` and `description`. List them with \
             `grep -H -m1 '^description:' okf/architecture/*.md`, or browse the directory. This index names no page, \
             so a new page never edits it and two pull requests with pages never conflict here \
             (okf/ops/okf-index.md).\n\n\
             * [Patterns](/architecture/patterns/index.md) - the pages in architecture/patterns/\n"
        );
        assert!(stale[1].1.contains("# Patterns\n\nEvery page here"));
        assert!(!stale[1].1.contains("central-lists"), "{}", stale[1].1);
        assert!(stale[2].1.contains("# Log\n\nOne file per change"));
        assert!(!stale[2].1.contains("2026-12-08-a"), "{}", stale[2].1);
    }

    #[test]
    fn a_new_log_entry_leaves_the_log_index_unchanged() {
        let before = stale(&bundle()).unwrap();
        let mut files = bundle();
        files.push(file(
            "okf/log/2026-12-10-b.md",
            "---\ntype: log-entry\n---\n\nAnother change.\n",
        ));
        let after = stale(&files).unwrap();
        let log = |indexes: &[(String, String)]| indexes.iter().find(|(path, _)| path == "okf/log/index.md").cloned();
        assert_eq!(log(&before), log(&after));
        files.push(file("okf/log/2026-12-10-c.md", "---\nbroken: [\n"));
        assert!(stale(&files).is_err_and(|problems| problems[0].starts_with("okf/log/2026-12-10-c.md")));
    }

    #[test]
    fn a_new_page_leaves_every_index_unchanged() {
        let before = stale(&bundle()).unwrap();
        let mut files = bundle();
        files.push(file("okf/architecture/zones.md", &page("Zones", "two zones")));
        files.push(file(
            "okf/architecture/patterns/registry.md",
            &page("Registry", "by directory"),
        ));
        assert_eq!(stale(&files).unwrap(), before);
    }

    #[test]
    fn an_index_that_matches_is_not_stale() {
        let mut files = bundle();
        let generated = stale(&files).unwrap();
        files.extend(generated);
        assert_eq!(stale(&files), Ok(vec![]));
    }

    #[test]
    fn an_edited_index_is_stale() {
        let mut files = bundle();
        let mut generated = stale(&files).unwrap();
        generated[0].1.push_str("* hand-written\n");
        files.extend(generated);
        let again = stale(&files).unwrap();
        assert_eq!(again.len(), 1);
        assert_eq!(again[0].0, "okf/architecture/index.md");
    }

    #[test]
    fn a_page_without_title_or_description_fails() {
        let mut files = bundle();
        files.push(file("okf/architecture/a.md", "---\ndescription: d\n---\n"));
        files.push(file("okf/architecture/b.md", "---\ntitle: T\ndescription:\n---\n"));
        files.push(file("okf/architecture/c.md", "no front matter"));
        let problems = stale(&files).unwrap_err();
        assert_eq!(problems.len(), 3);
        assert!(problems[0].starts_with("okf/architecture/a.md: front matter has no title"));
        assert!(problems[1].starts_with("okf/architecture/b.md: front matter has no description"));
        assert!(problems[2].starts_with("okf/architecture/c.md: "));
    }

    #[test]
    fn the_root_must_link_top_pages_and_first_level_directories() {
        let mut files = bundle();
        files[0].1 = "* [Overview](/overview.md) - x\n".to_owned();
        files.push(file("okf/open-points.md", &page("Open", "points")));
        let problems = stale(&files).unwrap_err();
        assert_eq!(
            problems,
            [
                "okf/index.md: links no (/open-points.md); add a line for it",
                "okf/index.md: links no (/architecture/index.md); add a line for it",
                "okf/index.md: links no (/log/index.md); add a line for it",
            ]
        );
    }

    #[test]
    fn capitalizes_directory_names() {
        assert_eq!(capitalize("ai-control"), "Ai control");
        assert_eq!(capitalize(""), "");
        assert_eq!(heading("ops", ""), "Ops");
    }

    #[test]
    fn check_mode_reports_and_write_mode_writes() {
        let stale = vec![("okf/a/index.md".to_owned(), "x".to_owned())];
        let problems = apply(None, &stale, |_, _| unreachable!()).unwrap_err();
        assert_eq!(
            problems,
            ["okf/a/index.md: not generated from the pages; run cargo xtask okf-index <files> --write"]
        );
        let written = std::cell::RefCell::new(Vec::new());
        apply(Some("--write"), &stale, |path, text| {
            written.borrow_mut().push(format!("{path}={text}"));
            Ok(())
        })
        .unwrap();
        assert_eq!(written.into_inner(), ["okf/a/index.md=x"]);
        let failed = apply(Some("--write"), &stale, |path, _| Err(format!("{path}: denied"))).unwrap_err();
        assert_eq!(failed, ["okf/a/index.md: denied"]);
        assert_eq!(apply(None, &[], |_, _| Ok(())), Ok(()));
    }
}
