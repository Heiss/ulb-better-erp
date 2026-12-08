//! `cargo xtask check-classes`: every model declares its information class
//! (SEC-01, `okf/architecture/zones.md`).
//!
//! A model is a struct under a `#[model]` attribute of Laravel for Rust. It
//! declares its class with `impl Classified for <Name>` (`ulb_core`); the
//! compiler already refuses an `impl` without `CLASS`, this check finds a
//! model without any `impl`.

use std::collections::BTreeSet;

/// Returns one finding per model without `impl Classified for <Name>` in
/// the same crate. `files` are `(path, source)` pairs; the result is
/// sorted by path.
pub fn check(files: &[(String, String)]) -> Vec<String> {
    let sources: Vec<(&str, String)> = files
        .iter()
        .map(|(path, text)| (path.as_str(), strip_comments(text)))
        .collect();
    let classified: BTreeSet<(&str, &str)> = sources
        .iter()
        .flat_map(|(path, text)| classified_names(text).into_iter().map(|name| (crate_of(path), name)))
        .collect();
    let mut problems: Vec<String> = sources
        .iter()
        .flat_map(|(path, text)| {
            model_names(text)
                .into_iter()
                .filter(|name| !classified.contains(&(crate_of(path), *name)))
                .map(move |name| {
                    format!("{path}: model `{name}` declares no information class (add `impl Classified for {name}`)")
                })
        })
        .collect();
    problems.sort();
    problems
}

/// The crate a path belongs to: `crates/bundles/<key>`, `crates/<name>`,
/// or the application at the root.
fn crate_of(path: &str) -> &str {
    let depth = if path.starts_with("crates/bundles/") {
        3
    } else if path.starts_with("crates/") {
        2
    } else {
        return ".";
    };
    path.match_indices('/')
        .nth(depth - 1)
        .map_or(path, |(index, _)| &path[..index])
}

/// The text without `//` and `/* */` comments, so that commented-out code
/// neither declares nor hides anything.
fn strip_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('/') {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        if tail.starts_with("//") {
            rest = tail.find('\n').map_or("", |end| &tail[end..]);
        } else if tail.starts_with("/*") {
            out.push(' ');
            rest = tail.find("*/").map_or("", |end| &tail[end + 2..]);
        } else {
            out.push('/');
            rest = &tail[1..];
        }
    }
    out.push_str(rest);
    out
}

/// Length of the attribute `#[...]` at the start of `text`, with balanced
/// brackets, or `None` if `text` does not start with a complete attribute.
fn attribute_len(text: &str) -> Option<usize> {
    if !text.starts_with("#[") {
        return None;
    }
    let mut depth = 0_usize;
    for (index, character) in text.char_indices() {
        match character {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return Some(index + 1);
                }
            }
            _ => {}
        }
    }
    None
}

fn is_model_attribute(attribute: &str) -> bool {
    let inner = attribute[2..attribute.len() - 1].trim();
    let path = inner.split('(').next().unwrap_or_default().trim();
    path == "model" || path == "laravel::model"
}

/// Names of the structs under a `#[model]` attribute, skipping further
/// attributes (also over several lines) and the visibility in between.
fn model_names(text: &str) -> Vec<&str> {
    let mut names = Vec::new();
    for (start, _) in text.match_indices("#[") {
        let Some(length) = attribute_len(&text[start..]) else {
            continue;
        };
        if !is_model_attribute(&text[start..start + length]) {
            continue;
        }
        let mut rest = text[start + length..].trim_start();
        while let Some(skip) = attribute_len(rest) {
            rest = rest[skip..].trim_start();
        }
        if let Some(after_pub) = rest.strip_prefix("pub") {
            rest = after_pub.trim_start();
            if rest.starts_with('(') {
                rest = rest.find(')').map_or("", |end| &rest[end + 1..]).trim_start();
            }
        }
        if let Some(name) = rest
            .strip_prefix("struct")
            .filter(|after| after.starts_with(char::is_whitespace))
            .and_then(|after| ident_after(after, ""))
        {
            names.push(name);
        }
    }
    names
}

/// Names after `Classified for` in `impl ... Classified for <Name>`.
fn classified_names(text: &str) -> Vec<&str> {
    text.lines()
        .map(str::trim)
        .filter(|line| line.starts_with("impl"))
        .filter_map(|line| ident_after(line, "Classified for "))
        .collect()
}

fn ident_after<'a>(line: &'a str, marker: &str) -> Option<&'a str> {
    let rest = line[line.find(marker)? + marker.len()..].trim_start();
    let end = rest
        .find(|character: char| !(character.is_alphanumeric() || character == '_'))
        .unwrap_or(rest.len());
    (end > 0).then(|| &rest[..end])
}

#[cfg(test)]
mod tests {
    use super::check;

    fn files(sources: &[(&str, &str)]) -> Vec<(String, String)> {
        sources
            .iter()
            .map(|(path, text)| ((*path).to_owned(), (*text).to_owned()))
            .collect()
    }

    const MODEL: &str = "#[model]\n#[derive(Authenticatable)]\n/// A user.\n\npub struct User {\n    pub id: u64,\n}\n";

    #[test]
    fn a_model_without_class_is_a_finding() {
        assert_eq!(
            check(&files(&[("src/models/user.rs", MODEL)])),
            ["src/models/user.rs: model `User` declares no information class (add `impl Classified for User`)"]
        );
    }

    #[test]
    fn an_impl_anywhere_in_the_sources_classifies_the_model() {
        let class =
            "impl ulb_core::Classified for User {\n    const CLASS: InformationClass = InformationClass::V2;\n}\n";
        assert_eq!(
            check(&files(&[
                ("src/models/user.rs", MODEL),
                ("src/models/classes.rs", class)
            ])),
            Vec::<String>::new()
        );
        let short = "impl Classified for User {}";
        assert_eq!(check(&files(&[("a.rs", MODEL), ("b.rs", short)])), Vec::<String>::new());
    }

    #[test]
    fn attribute_variants_are_recognised() {
        for attribute in [
            "#[model(table = \"rooms\")]",
            "#[laravel::model]",
            "#[laravel::model(x)]",
        ] {
            let text = format!("{attribute}\nstruct Room {{}}\n");
            assert_eq!(check(&files(&[("r.rs", &text)])).len(), 1, "{attribute}");
        }
    }

    #[test]
    fn other_structs_and_other_impls_are_ignored() {
        let text = "#[derive(Debug)]\npub struct Plain;\nimpl Display for Plain {}\n// impl Classified for Ghost\n#[modelling]\nstruct NotAModel;\n";
        assert_eq!(check(&files(&[("p.rs", text)])), Vec::<String>::new());
        let wrong = "#[model]\npub struct Ghost {}\n// impl Classified for Ghost\nimpl Classified for Ghosts {}\n";
        assert_eq!(check(&files(&[("g.rs", wrong)])).len(), 1);
    }

    #[test]
    fn findings_are_sorted_by_path() {
        let found = check(&files(&[
            ("z.rs", "#[model]\nstruct Z;"),
            ("a.rs", "#[model]\nstruct A;"),
        ]));
        assert!(found[0].starts_with("a.rs") && found[1].starts_with("z.rs"));
    }

    #[test]
    fn a_model_attribute_without_struct_is_ignored() {
        let none = Vec::<String>::new();
        assert_eq!(
            check(&files(&[("e.rs", "#[model]\nenum Kind {}\nstruct Later;")])),
            none
        );
        assert_eq!(check(&files(&[("f.rs", "#[model]\nimpl Classified for ;")])), none);
    }

    #[test]
    fn wrapped_attributes_and_one_line_models_are_found() {
        let wrapped =
            "#[model(\n    table = \"rooms\"\n)]\n#[derive(\n    Debug,\n    Clone,\n)]\npub(crate) struct Room {}\n";
        assert_eq!(check(&files(&[("src/r.rs", wrapped)])).len(), 1);
        assert_eq!(check(&files(&[("src/o.rs", "#[model] pub struct One;")])).len(), 1);
        assert_eq!(check(&files(&[("src/n.rs", "#[model]\nstruct\nNext;")])).len(), 1);
        assert_eq!(
            check(&files(&[("src/s.rs", "#[model]\nstructure Not;")])),
            Vec::<String>::new()
        );
    }

    #[test]
    fn commented_out_code_neither_declares_nor_hides() {
        let block = "#[model]\nstruct Ghost;\n/* impl Classified for Ghost {} */\n";
        assert_eq!(check(&files(&[("src/g.rs", block)])).len(), 1);
        let hidden = "// #[model]\nstruct Hidden;\n/* #[model] */ struct AlsoHidden; a / b";
        assert_eq!(check(&files(&[("src/h.rs", hidden)])), Vec::<String>::new());
    }

    #[test]
    fn an_impl_counts_only_in_the_models_crate() {
        let model = "#[model]\npub struct Entry;";
        let class = "impl Classified for Entry {}";
        let found = check(&files(&[
            ("crates/bundles/wiki/src/entry.rs", model),
            ("crates/bundles/wiki/src/classes.rs", class),
            ("crates/bundles/tickets/src/entry.rs", model),
            ("src/models/entry.rs", model),
            ("crates/core/src/entry.rs", model),
            ("crates/core/src/lib.rs", class),
        ]));
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].starts_with("crates/bundles/tickets/") && found[1].starts_with("src/models/"));
    }

    #[test]
    fn an_unclosed_attribute_is_ignored() {
        assert_eq!(check(&files(&[("u.rs", "#[model\nstruct U;")])), Vec::<String>::new());
    }
}
