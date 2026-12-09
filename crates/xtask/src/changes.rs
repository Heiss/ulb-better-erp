//! `cargo xtask check-changes`: changelog fragments in `changes/` and the
//! released `CHANGELOG.md` (`changes/README.md`, `okf/ops/release.md`,
//! `okf/architecture/changelog.md`). Every entry says what changed and why
//! (CHG-01).

use crate::frontmatter;

/// Allowed values of `art`.
pub const KINDS: [&str; 3] = ["neu", "geändert", "behoben"];
/// Maximum length of the text, in characters.
pub const MAX_CHARS: usize = 300;
/// Minimum length of the reason `warum`, in characters.
pub const MIN_REASON_CHARS: usize = 20;
/// Maximum length of the reason `warum`, in characters.
pub const MAX_REASON_CHARS: usize = 300;
/// Prefix of the reason line under an entry of `CHANGELOG.md`.
pub const REASON_PREFIX: &str = "  Warum: ";
/// Reasons that say nothing; compared case-insensitively with the start of
/// the reason.
const PLACEHOLDERS: [&str; 7] = ["todo", "tbd", "siehe", "fixme", "-", "...", "…"];

/// Checks the reason `warum` of a fragment whose text is `text`.
#[must_use]
pub fn check_reason(reason: Option<&str>, text: &str) -> Vec<String> {
    let Some(reason) = reason.map(str::trim).filter(|reason| !reason.is_empty()) else {
        return vec!["front matter needs `warum`: why the change was made (CHG-01)".to_owned()];
    };
    let mut problems = Vec::new();
    let chars = reason.chars().count();
    if chars < MIN_REASON_CHARS {
        problems.push(format!("`warum` has {chars} characters, at least {MIN_REASON_CHARS}"));
    }
    if chars > MAX_REASON_CHARS {
        problems.push(format!("`warum` has {chars} characters, at most {MAX_REASON_CHARS}"));
    }
    if !reason.ends_with(['.', '!', '?']) {
        problems.push("`warum` ends with `.`, `!` or `?`".to_owned());
    }
    let lower = reason.to_lowercase();
    if PLACEHOLDERS.iter().any(|placeholder| lower.starts_with(placeholder)) {
        problems.push("`warum` is a placeholder; say the reason".to_owned());
    }
    if normalized(reason) == normalized(text) {
        problems.push("`warum` repeats the text; say why, not what".to_owned());
    }
    problems
}

/// Text with whitespace collapsed and without closing punctuation, lower case.
fn normalized(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end_matches(['.', '!', '?'])
        .to_lowercase()
}

/// Checks `CHANGELOG.md`: every entry (`- ` line) of a version section is
/// followed by its reason line.
#[must_use]
pub fn check_changelog(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.lines().collect();
    lines
        .iter()
        .enumerate()
        .filter(|(_, line)| line.starts_with("- "))
        .filter_map(|(index, line)| {
            let reason = lines.get(index + 1).and_then(|next| next.strip_prefix(REASON_PREFIX));
            match reason {
                Some(reason) if reason.trim().chars().count() >= MIN_REASON_CHARS => None,
                _ => Some(format!(
                    "line {}: entry `{}` has no line `Warum: ...` below it (CHG-01)",
                    index + 1,
                    line.chars().take(40).collect::<String>()
                )),
            }
        })
        .collect()
}

/// Checks one fragment; returns the problems found.
#[must_use]
pub fn check_fragment(text: &str) -> Vec<String> {
    let doc = match frontmatter::parse(text) {
        Ok(doc) => doc,
        Err(error) => return vec![error],
    };
    let mut problems = Vec::new();
    match doc.fields.get("art") {
        Some(kind) if KINDS.contains(kind) => {}
        Some(kind) => problems.push(format!("art `{kind}` is not one of {KINDS:?}")),
        None => problems.push("front matter needs `art`".to_owned()),
    }
    let chars = doc.body.chars().count();
    if chars == 0 {
        problems.push("text is empty".to_owned());
    }
    if chars > MAX_CHARS {
        problems.push(format!("text has {chars} characters, at most {MAX_CHARS}"));
    }
    if doc.body.lines().any(|line| line.starts_with('#')) {
        problems.push("no headings in a fragment".to_owned());
    }
    if chars > 0 {
        problems.extend(check_reason(doc.fields.get("warum").copied(), doc.body));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const WHY: &str = "warum: Teams baten darum, weil Mails sonst verloren gingen.";

    fn with(art: &str, body: &str) -> String {
        format!("---\nart: {art}\n{WHY}\n---\n{body}\n")
    }

    #[test]
    fn valid_fragment_passes() {
        assert_eq!(
            check_fragment(&with("neu", "\nTickets per Mail.")),
            Vec::<String>::new()
        );
        assert_eq!(check_fragment(&with("geändert", "x")), Vec::<String>::new());
        assert_eq!(check_fragment(&with("behoben", "x")), Vec::<String>::new());
    }

    #[test]
    fn missing_or_empty_reason_fails() {
        let need = vec!["front matter needs `warum`: why the change was made (CHG-01)"];
        assert_eq!(check_fragment("---\nart: neu\n---\nx\n"), need);
        assert_eq!(check_fragment("---\nart: neu\nwarum:   \n---\nx\n"), need);
    }

    #[test]
    fn reason_length_is_bounded_in_characters() {
        let at = |n: usize| check_reason(Some(&format!("{}.", "ä".repeat(n - 1))), "x");
        assert_eq!(at(MIN_REASON_CHARS), Vec::<String>::new());
        assert_eq!(at(MIN_REASON_CHARS - 1), vec!["`warum` has 19 characters, at least 20"]);
        assert_eq!(at(MAX_REASON_CHARS), Vec::<String>::new());
        assert_eq!(
            at(MAX_REASON_CHARS + 1),
            vec!["`warum` has 301 characters, at most 300"]
        );
    }

    #[test]
    fn reason_needs_closing_punctuation() {
        for end in ['.', '!', '?'] {
            assert_eq!(
                check_reason(Some(&format!("Weil es lange dauerte{end}")), "x"),
                Vec::<String>::new()
            );
        }
        assert_eq!(
            check_reason(Some("Weil es lange dauerte"), "x"),
            vec!["`warum` ends with `.`, `!` or `?`"]
        );
    }

    #[test]
    fn placeholders_fail_in_any_case() {
        for reason in [
            "TODO: Grund nachtragen.",
            "tbd, kommt noch später.",
            "Siehe Pull Request 12.",
            "- kein Grund angegeben.",
            "... wird ergänzt werden.",
            "… wird ergänzt werden.",
            "FIXME bitte noch füllen.",
        ] {
            assert_eq!(
                check_reason(Some(reason), "x"),
                vec!["`warum` is a placeholder; say the reason"],
                "{reason}"
            );
        }
    }

    #[test]
    fn reason_that_repeats_the_text_fails() {
        assert_eq!(
            check_reason(
                Some("Tickets lassen sich per Mail anlegen."),
                "Tickets lassen sich\nper Mail anlegen"
            ),
            vec!["`warum` repeats the text; say why, not what"]
        );
    }

    #[test]
    fn changelog_entries_need_their_reason_line() {
        let good =
            "# Änderungen\n\n## 26.12.1 (2026-12-09)\n\n### Neu\n\n- Erstes.\n  Warum: Weil Teams es brauchten.\n";
        assert_eq!(check_changelog(good), Vec::<String>::new());
        assert_eq!(check_changelog("# Änderungen\n"), Vec::<String>::new());
        let bad = "## 26.12.1 (2026-12-09)\n\n- Erstes.\n- Zweites.\n  Warum: kurz\n- Drittes.";
        assert_eq!(
            check_changelog(bad),
            vec![
                "line 3: entry `- Erstes.` has no line `Warum: ...` below it (CHG-01)",
                "line 4: entry `- Zweites.` has no line `Warum: ...` below it (CHG-01)",
                "line 6: entry `- Drittes.` has no line `Warum: ...` below it (CHG-01)",
            ]
        );
    }

    #[test]
    fn wrong_or_missing_kind_fails() {
        assert_eq!(
            check_fragment(&with("new", "x")),
            vec![r#"art `new` is not one of ["neu", "geändert", "behoben"]"#]
        );
        assert_eq!(
            check_fragment(&format!("---\nfoo: bar\n{WHY}\n---\nx\n")),
            vec!["front matter needs `art`"]
        );
    }

    #[test]
    fn empty_text_fails() {
        assert_eq!(check_fragment("---\nart: neu\n---\n"), vec!["text is empty"]);
    }

    #[test]
    fn length_limit_counts_characters_not_bytes() {
        let exact = with("neu", &"ä".repeat(MAX_CHARS));
        assert_eq!(check_fragment(&exact), Vec::<String>::new());
        let long = with("neu", &"ä".repeat(MAX_CHARS + 1));
        assert_eq!(check_fragment(&long), vec!["text has 301 characters, at most 300"]);
    }

    #[test]
    fn headings_fail() {
        assert_eq!(
            check_fragment(&with("neu", "# Titel\nx")),
            vec!["no headings in a fragment"]
        );
    }

    #[test]
    fn missing_front_matter_fails() {
        assert_eq!(check_fragment("x"), vec!["must start with a front matter block (---)"]);
    }
}
