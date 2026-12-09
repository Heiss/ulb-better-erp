//! A minimal reader for the YAML front matter of Markdown files: flat
//! `key: value` lines between two `---` lines. Enough for changelog
//! fragments, log entries and OKF pages; only top-level lines (not
//! indented, not list items) are keys, the first of a key wins, and a
//! nested value is ignored.

use std::collections::BTreeMap;

/// Front matter and body of a Markdown file.
#[derive(Debug, PartialEq, Eq)]
pub struct Document<'a> {
    /// Keys and raw values of the front matter.
    pub fields: BTreeMap<&'a str, &'a str>,
    /// Text after the closing `---`, trimmed.
    pub body: &'a str,
}

/// Splits `text` into front matter and body.
///
/// # Errors
///
/// Fails when the file does not start with `---` or the front matter is not
/// closed.
pub fn parse(text: &str) -> Result<Document<'_>, String> {
    let rest = text
        .strip_prefix("---\n")
        .ok_or("must start with a front matter block (---)")?;
    let end = rest
        .find("\n---\n")
        .or_else(|| rest.strip_suffix("\n---").map(str::len))
        .ok_or("front matter is not closed with ---")?;
    let mut fields = BTreeMap::new();
    for (key, value) in rest[..end]
        .lines()
        .filter(|line| !line.starts_with([' ', '\t', '-']))
        .filter_map(|line| line.split_once(':'))
    {
        fields.entry(key.trim()).or_insert(value.trim());
    }
    let body = rest.get(end + 5..).unwrap_or("").trim();
    Ok(Document { fields, body })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fields_and_body() {
        let doc = parse("---\nart: neu\ntype:  x \n---\n\nHallo.\n").unwrap();
        assert_eq!(doc.fields.get("art"), Some(&"neu"));
        assert_eq!(doc.fields.get("type"), Some(&"x"));
        assert_eq!(doc.body, "Hallo.");
    }

    #[test]
    fn nested_keys_are_not_fields_and_the_first_key_wins() {
        let doc = parse("---\ntitle: Page\nsources:\n  - id: a\n    title: Source\n- title: Item\ntitle: Later\n---\n")
            .unwrap();
        assert_eq!(doc.fields.get("title"), Some(&"Page"));
        assert_eq!(doc.fields.get("sources"), Some(&""));
        assert_eq!(doc.fields.len(), 2);
    }

    #[test]
    fn closed_at_end_of_file_has_empty_body() {
        let doc = parse("---\nart: neu\n---").unwrap();
        assert_eq!(doc.fields.len(), 1);
        assert_eq!(doc.body, "");
    }

    #[test]
    fn missing_start_fails() {
        assert!(parse("art: neu\n---\n").is_err());
    }

    #[test]
    fn unclosed_fails() {
        assert!(parse("---\nart: neu\n").is_err());
    }
}
