//! `cargo xtask check-log`: entries of the update log in `okf/log/`.
//! One new file per entry, never an edit of another entry
//! (`okf/ops/branching-release.md`).

use crate::frontmatter;

/// Allowed values of `kind`.
pub const KINDS: [&str; 7] = [
    "Decision",
    "Decision and code",
    "Code",
    "Feature",
    "Fix",
    "Update",
    "Docs",
];

fn is_date(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 10
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            4 | 7 => *byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

fn is_minute(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes.len() == 5
        && bytes.iter().enumerate().all(|(index, byte)| match index {
            2 => *byte == b':',
            _ => byte.is_ascii_digit(),
        })
}

/// Checks the file name `<YYYY-MM-DD>-<short-name>.md`; returns its date.
fn check_name(name: &str) -> Result<&str, String> {
    let stem = name
        .strip_suffix(".md")
        .ok_or_else(|| format!("`{name}` must end in .md"))?;
    let (date, short) = (stem.get(..10).unwrap_or(""), stem.get(11..).unwrap_or(""));
    if !is_date(date) || stem.as_bytes().get(10) != Some(&b'-') || short.is_empty() {
        return Err(format!("`{name}` must be named <YYYY-MM-DD>-<short-name>.md"));
    }
    Ok(date)
}

/// Checks one log entry given its file name and text.
#[must_use]
pub fn check_entry(name: &str, text: &str) -> Vec<String> {
    let file_date = match check_name(name) {
        Ok(date) => date,
        Err(error) => return vec![error],
    };
    let doc = match frontmatter::parse(text) {
        Ok(doc) => doc,
        Err(error) => return vec![error],
    };
    let mut problems = Vec::new();
    if doc.fields.get("type") != Some(&"log-entry") {
        problems.push("`type` must be `log-entry`".to_owned());
    }
    let stamp = doc.fields.get("date").copied().unwrap_or("");
    let valid_stamp = stamp
        .split_once('T')
        .is_some_and(|(day, minute)| is_date(day) && is_minute(minute.trim_end_matches('Z')));
    if !valid_stamp {
        problems.push(format!("`date` `{stamp}` must be YYYY-MM-DDTHH:MM in UTC"));
    } else if !stamp.starts_with(file_date) {
        problems.push(format!("`date` `{stamp}` does not match the file name"));
    }
    match doc.fields.get("kind") {
        Some(kind) if KINDS.contains(kind) => {}
        other => problems.push(format!("`kind` {other:?} is not one of {KINDS:?}")),
    }
    if doc.body.is_empty() {
        problems.push("entry text is empty".to_owned());
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "---\ntype: log-entry\ndate: 2026-12-08T16:40\nkind: Code\n---\n\nRepo set up.\n";

    #[test]
    fn date_and_minute_shapes() {
        assert!(is_date("2026-12-08"));
        assert!(!is_date("2026-12-081"));
        assert!(!is_date("2026a12-08"));
        assert!(!is_date("2026-12-0x"));
        assert!(is_minute("16:40"));
        assert!(!is_minute("16:401"));
        assert!(!is_minute("16-40"));
        assert!(!is_minute("1x:40"));
    }

    #[test]
    fn valid_entry_passes() {
        assert_eq!(check_entry("2026-12-08-repo-setup.md", GOOD), Vec::<String>::new());
        let zulu = GOOD.replace("16:40", "16:40Z");
        assert_eq!(check_entry("2026-12-08-repo-setup.md", &zulu), Vec::<String>::new());
    }

    #[test]
    fn every_kind_is_accepted() {
        for kind in KINDS {
            let text = GOOD.replace("kind: Code", &format!("kind: {kind}"));
            assert_eq!(check_entry("2026-12-08-x.md", &text), Vec::<String>::new(), "{kind}");
        }
    }

    #[test]
    fn bad_names_fail() {
        for name in [
            "2026-12-08.md",
            "2026-12-08-x.txt",
            "20261208-x.md",
            "2026-12-08_x.md",
            "x.md",
        ] {
            assert_eq!(check_entry(name, GOOD).len(), 1, "{name}");
        }
    }

    #[test]
    fn date_must_match_name_and_have_minutes() {
        assert_eq!(
            check_entry("2026-12-09-x.md", GOOD),
            vec!["`date` `2026-12-08T16:40` does not match the file name"]
        );
        let no_time = GOOD.replace("2026-12-08T16:40", "2026-12-08");
        assert_eq!(
            check_entry("2026-12-08-x.md", &no_time),
            vec!["`date` `2026-12-08` must be YYYY-MM-DDTHH:MM in UTC"]
        );
        let bad_minute = GOOD.replace("16:40", "16-40");
        assert_eq!(check_entry("2026-12-08-x.md", &bad_minute).len(), 1);
        let bad_day = GOOD.replace("2026-12-08T", "2026/12/08T");
        assert_eq!(check_entry("2026-12-08-x.md", &bad_day).len(), 1);
    }

    #[test]
    fn type_kind_and_body_are_required() {
        let text = "---\ntype: note\ndate: 2026-12-08T16:40\nkind: Chore\n---\n";
        assert_eq!(check_entry("2026-12-08-x.md", text).len(), 3);
    }

    #[test]
    fn missing_front_matter_fails() {
        assert_eq!(check_entry("2026-12-08-x.md", "text").len(), 1);
    }
}
