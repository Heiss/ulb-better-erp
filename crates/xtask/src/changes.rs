//! `cargo xtask check-changes`: changelog fragments in `changes/`
//! (`changes/README.md`, `okf/ops/branching-release.md`).

use crate::frontmatter;

/// Allowed values of `art`.
pub const KINDS: [&str; 3] = ["neu", "geändert", "behoben"];
/// Maximum length of the text, in characters.
pub const MAX_CHARS: usize = 300;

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
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_fragment_passes() {
        assert_eq!(
            check_fragment("---\nart: neu\n---\n\nTickets per Mail.\n"),
            Vec::<String>::new()
        );
        assert_eq!(check_fragment("---\nart: geändert\n---\nx\n"), Vec::<String>::new());
        assert_eq!(check_fragment("---\nart: behoben\n---\nx\n"), Vec::<String>::new());
    }

    #[test]
    fn wrong_or_missing_kind_fails() {
        assert_eq!(
            check_fragment("---\nart: new\n---\nx\n"),
            vec![r#"art `new` is not one of ["neu", "geändert", "behoben"]"#]
        );
        assert_eq!(
            check_fragment("---\nfoo: bar\n---\nx\n"),
            vec!["front matter needs `art`"]
        );
    }

    #[test]
    fn empty_text_fails() {
        assert_eq!(check_fragment("---\nart: neu\n---\n"), vec!["text is empty"]);
    }

    #[test]
    fn length_limit_counts_characters_not_bytes() {
        let exact = format!("---\nart: neu\n---\n{}\n", "ä".repeat(MAX_CHARS));
        assert_eq!(check_fragment(&exact), Vec::<String>::new());
        let long = format!("---\nart: neu\n---\n{}\n", "ä".repeat(MAX_CHARS + 1));
        assert_eq!(check_fragment(&long), vec!["text has 301 characters, at most 300"]);
    }

    #[test]
    fn headings_fail() {
        assert_eq!(
            check_fragment("---\nart: neu\n---\n# Titel\nx\n"),
            vec!["no headings in a fragment"]
        );
    }

    #[test]
    fn missing_front_matter_fails() {
        assert_eq!(check_fragment("x"), vec!["must start with a front matter block (---)"]);
    }
}
