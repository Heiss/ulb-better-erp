//! `cargo xtask check-classes`: every model declares its information class
//! (SEC-01, `okf/architecture/zones.md`).
//!
//! A model is a struct under a `#[model]` attribute of Laravel for Rust. It
//! declares its class with `impl Classified for <Name>` (`ulb_core`); the
//! compiler already refuses an `impl` without `CLASS`, this check finds a
//! model without any `impl`.

use std::collections::BTreeSet;

/// Returns one finding per model without `impl Classified for <Name>`.
/// `files` are `(path, source)` pairs; the result is sorted by path.
pub fn check(files: &[(String, String)]) -> Vec<String> {
    let classified: BTreeSet<&str> = files.iter().flat_map(|(_, text)| classified_names(text)).collect();
    let mut problems: Vec<String> = files
        .iter()
        .flat_map(|(path, text)| {
            model_names(text)
                .into_iter()
                .filter(|name| !classified.contains(name))
                .map(move |name| {
                    format!("{path}: model `{name}` declares no information class (add `impl Classified for {name}`)")
                })
        })
        .collect();
    problems.sort();
    problems
}

fn is_model_attribute(line: &str) -> bool {
    ["#[model]", "#[model(", "#[laravel::model]", "#[laravel::model("]
        .iter()
        .any(|start| line.starts_with(start))
}

/// Names of the structs that follow a `#[model]` attribute, skipping other
/// attributes and comments in between.
fn model_names(text: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut pending = false;
    for line in text.lines().map(str::trim) {
        if is_model_attribute(line) {
            pending = true;
        } else if pending && !(line.starts_with("#[") || line.starts_with("//") || line.is_empty()) {
            if let Some(name) = ident_after(line, "struct ") {
                names.push(name);
            }
            pending = false;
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
    let rest = &line[line.find(marker)? + marker.len()..];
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
}
