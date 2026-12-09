//! Release metadata from changelog fragments (`okf/ops/release.md`): the
//! next `CalVer` version, the German changelog section, and the notes of
//! one released version. Pure functions; `commands/release_*.rs` do the I/O.

use crate::frontmatter;

/// The section headings, in this order, for the fragment kinds of
/// `changes::KINDS`.
const SECTIONS: [(&str, &str); 3] = [("neu", "Neu"), ("geändert", "Geändert"), ("behoben", "Behoben")];

/// Title line of `CHANGELOG.md`.
pub const CHANGELOG_TITLE: &str = "# Änderungen";

/// Next version in `CalVer` `YY.M.MICRO` for the release month `year`/`month`
/// (four-digit year, month 1 to 12): one more than the highest MICRO of that
/// month among `tags`, starting at 1. Tags that are not versions are ignored.
#[must_use]
pub fn next_version(year: u32, month: u32, tags: &[String]) -> String {
    let prefix = (year % 100, month);
    let highest = tags
        .iter()
        .filter_map(|tag| parse_version(tag))
        .filter(|(yy, mm, _)| (*yy, *mm) == prefix)
        .map(|(_, _, micro)| micro)
        .max()
        .unwrap_or(0);
    format!("{}.{}.{}", prefix.0, prefix.1, highest + 1)
}

/// `YY.M.MICRO` as numbers; `None` for anything else (also with a `v`).
#[must_use]
pub fn parse_version(tag: &str) -> Option<(u32, u32, u32)> {
    let mut parts = tag.split('.');
    let mut number = || -> Option<u32> {
        let part = parts.next()?;
        if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        part.parse().ok()
    };
    let version = (number()?, number()?, number()?);
    (parts.next().is_none() && (1..=12).contains(&version.1)).then_some(version)
}

/// One changelog fragment: file name and content.
pub type Fragment = (String, String);

/// The changelog section of `version` released on `date` (`YYYY-MM-DD`):
/// fragments grouped by kind, sorted by file name inside a group, one list
/// item each with its reason line (`changes::REASON_PREFIX`, CHG-01).
///
/// # Errors
///
/// Fails when there is no fragment, or a fragment has no known `art` or no
/// `warum`; the message names the file.
pub fn section(version: &str, date: &str, fragments: &[Fragment]) -> Result<String, Vec<String>> {
    if fragments.is_empty() {
        return Err(vec![
            "no changelog fragments in changes/: nothing to release".to_owned(),
        ]);
    }
    let mut sorted: Vec<&Fragment> = fragments.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    let mut problems = Vec::new();
    let mut groups: [Vec<String>; 3] = Default::default();
    for (name, text) in sorted {
        match frontmatter::parse(text) {
            Ok(doc) => match (
                SECTIONS
                    .iter()
                    .position(|(kind, _)| doc.fields.get("art") == Some(kind)),
                doc.fields
                    .get("warum")
                    .map(|reason| reason.trim())
                    .filter(|reason| !reason.is_empty()),
            ) {
                (Some(index), Some(reason)) => groups[index].push(item(doc.body, reason)),
                (None, _) => problems.push(format!("{name}: art is not one of neu, geändert, behoben")),
                (_, None) => problems.push(format!("{name}: front matter needs `warum`")),
            },
            Err(error) => problems.push(format!("{name}: {error}")),
        }
    }
    if !problems.is_empty() {
        return Err(problems);
    }
    let mut out = format!("## {version} ({date})\n");
    for ((_, heading), items) in SECTIONS.iter().zip(&groups) {
        if !items.is_empty() {
            out.push_str("\n### ");
            out.push_str(heading);
            out.push_str("\n\n");
            for entry in items {
                out.push_str(entry);
            }
        }
    }
    Ok(out)
}

/// A list item: the fragment text joined into one line, then its reason.
fn item(body: &str, reason: &str) -> String {
    let line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("- {}\n{}{}\n", line(body), crate::changes::REASON_PREFIX, line(reason))
}

/// `CHANGELOG.md` with `section` as the newest entry below the title.
#[must_use]
pub fn prepend(changelog: &str, section: &str) -> String {
    let rest = changelog
        .strip_prefix(CHANGELOG_TITLE)
        .map_or(changelog, |rest| rest.trim_start_matches('\n'));
    let rest = rest.trim_end();
    if rest.is_empty() {
        format!("{CHANGELOG_TITLE}\n\n{section}")
    } else {
        format!("{CHANGELOG_TITLE}\n\n{section}\n{rest}\n")
    }
}

/// The body of the section of `version` in `changelog`, without its
/// heading; `None` when the version has no section.
#[must_use]
pub fn notes<'a>(changelog: &'a str, version: &str) -> Option<&'a str> {
    let heading = format!("## {version} (");
    let start = changelog.lines().position(|line| line.starts_with(&heading))?;
    let offset: usize = changelog.lines().take(start + 1).map(|line| line.len() + 1).sum();
    let body = changelog.get(offset..).unwrap_or("");
    let end = body.find("\n## ").unwrap_or(body.len());
    Some(body[..end].trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tags(list: &[&str]) -> Vec<String> {
        list.iter().map(|tag| (*tag).to_owned()).collect()
    }

    fn fragment(name: &str, art: &str, body: &str) -> Fragment {
        (
            name.to_owned(),
            format!("---\nart: {art}\nwarum: Grund {name}.\n---\n\n{body}\n"),
        )
    }

    #[test]
    fn first_release_of_a_month_is_micro_one() {
        assert_eq!(next_version(2026, 12, &[]), "26.12.1");
        assert_eq!(next_version(2027, 1, &tags(&["26.12.4"])), "27.1.1");
    }

    #[test]
    fn next_micro_follows_the_highest_of_the_month() {
        let existing = tags(&[
            "26.12.1",
            "26.12.10",
            "26.12.2",
            "26.11.7",
            "v26.12.99",
            "26.12.x",
            "latest",
        ]);
        assert_eq!(next_version(2026, 12, &existing), "26.12.11");
    }

    #[test]
    fn versions_are_three_numbers_with_a_valid_month() {
        assert_eq!(parse_version("26.12.3"), Some((26, 12, 3)));
        for bad in [
            "v26.12.3",
            "26.13.1",
            "26.0.1",
            "26.12",
            "26.12.3.1",
            "26..1",
            "26.12.+1",
            "a.b.c",
        ] {
            assert_eq!(parse_version(bad), None, "{bad}");
        }
    }

    #[test]
    fn section_groups_by_kind_in_a_fixed_order() {
        let fragments = vec![
            fragment("b-fix.md", "behoben", "Ein Fehler\nist weg."),
            fragment("z-new.md", "neu", "Zweites Neues."),
            fragment("a-new.md", "neu", "Erstes Neues."),
            fragment("m-changed.md", "geändert", "Anders."),
        ];
        assert_eq!(
            section("26.12.1", "2026-12-08", &fragments),
            Ok("## 26.12.1 (2026-12-08)\n\n### Neu\n\n- Erstes Neues.\n  Warum: Grund a-new.md.\n- Zweites Neues.\n  Warum: Grund z-new.md.\n\n### Geändert\n\n- Anders.\n  Warum: Grund m-changed.md.\n\n### Behoben\n\n- Ein Fehler ist weg.\n  Warum: Grund b-fix.md.\n".to_owned())
        );
    }

    #[test]
    fn empty_groups_are_left_out() {
        let fragments = vec![fragment("x.md", "behoben", "Nur ein Fix.")];
        assert_eq!(
            section("26.12.2", "2026-12-09", &fragments),
            Ok("## 26.12.2 (2026-12-09)\n\n### Behoben\n\n- Nur ein Fix.\n  Warum: Grund x.md.\n".to_owned())
        );
    }

    #[test]
    fn no_fragments_or_bad_fragments_fail() {
        assert!(section("26.12.1", "2026-12-08", &[]).is_err());
        let bad = vec![
            fragment("a.md", "new", "x"),
            ("b.md".to_owned(), "no front matter".to_owned()),
            fragment("c.md", "neu", "ok"),
            ("d.md".to_owned(), "---\nart: neu\n---\nOhne Grund.\n".to_owned()),
        ];
        let problems = section("26.12.1", "2026-12-08", &bad).unwrap_err();
        assert_eq!(problems.len(), 3);
        assert!(problems[0].starts_with("a.md: "), "{problems:?}");
        assert!(problems[1].starts_with("b.md: "), "{problems:?}");
        assert_eq!(problems[2], "d.md: front matter needs `warum`");
    }

    #[test]
    fn prepend_puts_the_newest_section_first() {
        let first = prepend("", "## 26.12.1 (2026-12-08)\n\n- a\n");
        assert_eq!(first, "# Änderungen\n\n## 26.12.1 (2026-12-08)\n\n- a\n");
        let second = prepend(&first, "## 26.12.2 (2026-12-09)\n\n- b\n");
        assert_eq!(
            second,
            "# Änderungen\n\n## 26.12.2 (2026-12-09)\n\n- b\n\n## 26.12.1 (2026-12-08)\n\n- a\n"
        );
    }

    #[test]
    fn notes_returns_one_section_without_its_heading() {
        let changelog = "# Änderungen\n\n## 26.12.2 (2026-12-09)\n\n- b\n\n## 26.12.1 (2026-12-08)\n\n### Neu\n\n- a\n";
        assert_eq!(notes(changelog, "26.12.2"), Some("- b"));
        assert_eq!(notes(changelog, "26.12.1"), Some("### Neu\n\n- a"));
        assert_eq!(notes(changelog, "26.12.3"), None);
        assert_eq!(notes(changelog, "26.12"), None);
    }
}
