//! `cargo xtask conflict-markers`: no merge conflict markers in the files a
//! pull request adds or changes.
//!
//! Found 2026-12-08: after a merge of `main`, conflict markers were committed
//! in a Markdown file. The compilers catch them in Rust and TypeScript, but
//! not in Markdown, JSON, YAML or TOML. A line that starts with seven `<`,
//! `>` or `|` followed by a space or the line end is a marker. A line of
//! seven `=` is one only in a file that also has a `<` or `>` marker, because
//! in Markdown it can underline a heading.

/// Whether `line` starts with `ch` seven times, then a space or the end.
fn is_marker(line: &str, ch: char) -> bool {
    let line = line.trim_end_matches('\r');
    let rest = line.strip_prefix(&ch.to_string().repeat(7));
    rest.is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
}

/// The 1-based line numbers of the conflict markers in `text`.
#[must_use]
pub fn markers(text: &str) -> Vec<usize> {
    let has_side = text
        .lines()
        .any(|line| ['<', '>'].iter().any(|&ch| is_marker(line, ch)));
    text.lines()
        .enumerate()
        .filter(|(_, line)| {
            is_marker(line, '<') || is_marker(line, '>') || is_marker(line, '|') || (has_side && is_marker(line, '='))
        })
        .map(|(index, _)| index + 1)
        .collect()
}

/// One line per marker in the `files` (path and text).
#[must_use]
pub fn check(files: &[(String, String)]) -> Vec<String> {
    files
        .iter()
        .flat_map(|(path, text)| {
            markers(text)
                .into_iter()
                .map(move |line| format!("{path}:{line}: merge conflict marker; resolve the conflict"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marker(ch: char, rest: &str) -> String {
        format!("{}{rest}", ch.to_string().repeat(7))
    }

    #[test]
    fn a_conflict_block_is_found() {
        let text = [
            "# Title",
            &marker('<', " HEAD"),
            "ours",
            &marker('=', ""),
            "theirs",
            &marker('>', " origin/main"),
            "",
        ]
        .join("\n");
        assert_eq!(markers(&text), vec![2, 4, 6]);
        let diff3 = [
            marker('<', ""),
            marker('|', " base"),
            marker('=', ""),
            marker('>', "\r"),
        ]
        .join("\n");
        assert_eq!(markers(&diff3), vec![1, 2, 3, 4]);
    }

    #[test]
    fn a_setext_heading_and_longer_runs_are_no_markers() {
        let heading = ["Title", &marker('=', ""), "text"].join("\n");
        assert_eq!(markers(&heading), Vec::<usize>::new());
        let longer = [marker('<', "<"), marker('>', ">x"), format!(" {}", marker('<', ""))].join("\n");
        assert_eq!(markers(&longer), Vec::<usize>::new());
    }

    #[test]
    fn findings_name_file_and_line() {
        let files = vec![
            ("a.md".to_owned(), ["x", &marker('>', " b")].join("\n")),
            ("b.md".to_owned(), "clean\n".to_owned()),
        ];
        assert_eq!(
            check(&files),
            vec!["a.md:2: merge conflict marker; resolve the conflict".to_owned()]
        );
    }
}
