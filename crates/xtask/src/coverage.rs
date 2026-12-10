//! `cargo xtask coverage-gate`: line coverage floors from a cargo-llvm-cov
//! JSON report (`cargo llvm-cov --json --summary-only`).
//!
//! Replaces mutation testing on pull requests (owner, 2026-12-08: mutation
//! runs on the release pull request only). Two rules:
//!
//! * every Rust file a pull request changes reaches its floor, by default
//!   [`DEFAULT_FLOOR`] percent of its lines;
//! * the whole workspace reaches the `TOTAL` floor.
//!
//! A file that holds nothing but `#[model]` structs is exempt from both
//! rules: llvm-cov counts the macro expansion, which no successful call
//! fully runs. [`is_model_only`] verifies the source, so the exemption
//! cannot be copied for a file with logic.
//!
//! Floors live in `coverage-floors.txt` (`<path> <percent>`, `TOTAL
//! <percent>`) and are only raised; `cargo xtask ratchet` rejects a lowered
//! floor (`okf/ops/ci.md`).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

/// Floor of a changed file that has no line in the floors file, in percent.
pub const DEFAULT_FLOOR: f64 = 80.0;

/// Key of the workspace floor in the floors file.
pub const TOTAL: &str = "TOTAL";

/// Covered and countable lines.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Lines {
    /// Lines executed by the tests.
    pub covered: u64,
    /// Lines that can be executed.
    pub count: u64,
}

impl Lines {
    /// Coverage in percent; nothing to execute counts as 100.
    #[must_use]
    #[expect(clippy::cast_precision_loss, reason = "line counts stay far below 2^52")]
    pub fn percent(self) -> f64 {
        if self.count == 0 {
            100.0
        } else {
            self.covered as f64 * 100.0 / self.count as f64
        }
    }
}

fn lines_of(summary: &Value) -> Option<Lines> {
    Some(Lines {
        covered: summary["lines"]["covered"].as_u64()?,
        count: summary["lines"]["count"].as_u64()?,
    })
}

/// Lines per file (paths relative to `root`) and the workspace total.
///
/// # Errors
///
/// Fails when the report is not a cargo-llvm-cov JSON export.
pub fn read(report: &Value, root: &str) -> Result<(BTreeMap<String, Lines>, Lines), String> {
    let data = &report["data"][0];
    let files = data["files"].as_array().ok_or("report has no `data[0].files` list")?;
    let total = lines_of(&data["totals"]).ok_or("report has no `data[0].totals.lines`")?;
    let prefix = format!("{}/", root.trim_end_matches('/'));
    let mut out = BTreeMap::new();
    for file in files {
        let name = file["filename"].as_str().ok_or("a file has no `filename`")?;
        let lines = lines_of(&file["summary"]).ok_or_else(|| format!("{name}: no line summary"))?;
        out.insert(name.strip_prefix(&prefix).unwrap_or(name).to_owned(), lines);
    }
    Ok((out, total))
}

/// Whether a Rust source holds nothing but `#[model]` structs: comments,
/// `use` lines, `#[model]`, `#[default]` and `#[serde]` attributes,
/// `pub struct` headers, `pub` fields and closing braces. Any function,
/// `impl`, statement or other item makes it `false`.
#[must_use]
pub fn is_model_only(source: &str) -> bool {
    let mut has_model = false;
    for line in source.lines().map(str::trim) {
        let allowed = line.is_empty()
            || line.starts_with("//")
            || (line.starts_with("use ") && line.ends_with(';'))
            || line == "}"
            || line.starts_with("#[default")
            || line.starts_with("#[serde(")
            || is_struct_header(line)
            || is_field(line);
        if line.starts_with("#[model") && line.ends_with(']') {
            has_model = true;
        } else if !allowed {
            return false;
        }
    }
    has_model
}

fn is_struct_header(line: &str) -> bool {
    line.strip_prefix("pub struct ")
        .and_then(|rest| rest.strip_suffix(" {"))
        .is_some_and(|name| !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
}

fn is_field(line: &str) -> bool {
    line.strip_prefix("pub ")
        .and_then(|rest| rest.strip_suffix(','))
        .and_then(|rest| rest.split_once(": "))
        .is_some_and(|(name, ty)| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
                && !ty.is_empty()
                && ty.chars().all(|c| c.is_ascii_alphanumeric() || "<>:_, ".contains(c))
        })
}

/// Most code lines (not blank, not comments) of a thin wrapper.
pub const THIN_WRAPPER_LINES: usize = 30;

/// Whether a Rust source is a thin wrapper around tested code: at most
/// [`THIN_WRAPPER_LINES`] code lines and no branch or loop (`if`, `else`,
/// `match`, `for`, `while`, `loop`) and no `unsafe`. Error propagation
/// with `?` is allowed.
#[must_use]
pub fn is_thin_wrapper(source: &str) -> bool {
    let code: Vec<&str> = source
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("//"))
        .collect();
    let branching = ["if", "else", "match", "for", "while", "loop", "unsafe"];
    code.len() <= THIN_WRAPPER_LINES
        && !code.iter().any(|line| {
            // `impl Trait for Type` is no loop.
            let header = line.starts_with("impl ") || line.starts_with("impl<");
            line.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .any(|word| branching.contains(&word) && !(header && word == "for"))
        })
}

/// Whether a path has the role of a wrapper: a `cargo xtask` command module
/// or a `shell.rs` around external programs. Only such files may use the
/// thin-wrapper exemption; a short handler in `src/` keeps the floor.
#[must_use]
pub fn is_wrapper_path(path: &str) -> bool {
    path.starts_with("crates/xtask/src/commands/") || path == "shell.rs" || path.ends_with("/shell.rs")
}

/// The files of the report whose source (read with `source`) is model-only,
/// or that are a thin wrapper at a wrapper path; the gate exempts them.
pub fn exempt_files(files: &BTreeMap<String, Lines>, source: impl Fn(&str) -> Option<String>) -> BTreeSet<String> {
    files
        .keys()
        .filter(|path| {
            std::path::Path::new(path).extension().is_some_and(|ext| ext == "rs")
                && source(path)
                    .is_some_and(|text| is_model_only(&text) || (is_wrapper_path(path) && is_thin_wrapper(&text)))
        })
        .cloned()
        .collect()
}

/// The workspace total without the files listed at a floor of 0 (entry
/// points and thin shells, tested by other jobs or through fakes) and
/// without the verified files in `exempt` (model-only, thin wrappers).
#[must_use]
pub fn counted_total(
    files: &BTreeMap<String, Lines>,
    floors: &BTreeMap<String, f64>,
    exempt: &BTreeSet<String>,
) -> Lines {
    files
        .iter()
        .filter(|(path, _)| !exempt.contains(*path) && floors.get(*path).is_none_or(|floor| *floor > 0.0))
        .fold(Lines::default(), |sum, (_, lines)| Lines {
            covered: sum.covered + lines.covered,
            count: sum.count + lines.count,
        })
}

/// One line per failing changed file and for a failing total; changed
/// files in `exempt` (model-only) are skipped.
#[must_use]
pub fn check(
    files: &BTreeMap<String, Lines>,
    total: Lines,
    changed: &[String],
    floors: &BTreeMap<String, f64>,
    exempt: &BTreeSet<String>,
) -> Vec<String> {
    let mut problems: Vec<String> = changed
        .iter()
        .filter(|path| !exempt.contains(*path))
        .filter_map(|path| {
            let lines = files.get(path)?;
            let floor = floors.get(path).copied().unwrap_or(DEFAULT_FLOOR);
            let percent = lines.percent();
            (percent < floor).then(|| {
                format!(
                    "{path}: {percent:.1} % of lines ({} of {}) is below the floor {floor:.1} %",
                    lines.covered, lines.count
                )
            })
        })
        .collect();
    if let Some(&floor) = floors.get(TOTAL) {
        let percent = total.percent();
        if percent < floor {
            problems.push(format!(
                "workspace: {percent:.1} % of lines is below the floor {floor:.1} %"
            ));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn file(name: &str, covered: u64, count: u64) -> Value {
        json!({"filename": name, "summary": {"lines": {"covered": covered, "count": count}}})
    }

    fn report() -> Value {
        json!({"data": [{
            "files": [file("/w/a.rs", 9, 10), file("/w/b.rs", 7, 10), file("/elsewhere/c.rs", 0, 0)],
            "totals": {"lines": {"covered": 16, "count": 20}}
        }]})
    }

    fn floors(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), *v)).collect()
    }

    #[test]
    fn percent_of_nothing_is_full() {
        assert!((Lines::default().percent() - 100.0).abs() < f64::EPSILON);
        assert!((Lines { covered: 1, count: 4 }.percent() - 25.0).abs() < f64::EPSILON);
    }

    #[test]
    fn read_strips_the_root_and_keeps_foreign_paths() {
        let (files, total) = read(&report(), "/w/").unwrap();
        assert_eq!(files["a.rs"], Lines { covered: 9, count: 10 });
        assert_eq!(files["b.rs"], Lines { covered: 7, count: 10 });
        assert!(files.contains_key("/elsewhere/c.rs"));
        assert_eq!(total, Lines { covered: 16, count: 20 });
    }

    #[test]
    fn read_rejects_other_json() {
        assert!(read(&json!({}), "/w").is_err());
        assert!(read(&json!({"data": [{"files": []}]}), "/w").is_err());
        assert!(
            read(
                &json!({"data": [{"files": [{"summary": {}}], "totals": {"lines": {"covered": 0, "count": 0}}}]}),
                "/w"
            )
            .is_err()
        );
        assert!(
            read(
                &json!({"data": [{"files": [{"filename": "x"}], "totals": {"lines": {"covered": 0, "count": 0}}}]}),
                "/w"
            )
            .is_err()
        );
    }

    #[test]
    fn only_changed_files_meet_the_default_floor() {
        let (files, total) = read(&report(), "/w").unwrap();
        let none = floors(&[]);
        assert_eq!(
            check(&files, total, &["a.rs".to_owned()], &none, &BTreeSet::new()),
            Vec::<String>::new()
        );
        let failing = check(
            &files,
            total,
            &["b.rs".to_owned(), "gone.rs".to_owned()],
            &none,
            &BTreeSet::new(),
        );
        assert_eq!(
            failing,
            vec!["b.rs: 70.0 % of lines (7 of 10) is below the floor 80.0 %".to_owned()]
        );
        assert_eq!(check(&files, total, &[], &none, &BTreeSet::new()), Vec::<String>::new());
    }

    #[test]
    fn a_listed_floor_wins_and_equal_passes() {
        let (files, total) = read(&report(), "/w").unwrap();
        assert_eq!(
            check(
                &files,
                total,
                &["b.rs".to_owned()],
                &floors(&[("b.rs", 70.0)]),
                &BTreeSet::new()
            ),
            Vec::<String>::new()
        );
        assert_eq!(
            check(
                &files,
                total,
                &["a.rs".to_owned()],
                &floors(&[("a.rs", 95.0)]),
                &BTreeSet::new()
            )
            .len(),
            1
        );
    }

    #[test]
    fn the_counted_total_leaves_out_files_at_floor_zero() {
        let (files, _) = read(&report(), "/w").unwrap();
        assert_eq!(
            counted_total(&files, &floors(&[]), &BTreeSet::new()),
            Lines { covered: 16, count: 20 }
        );
        assert_eq!(
            counted_total(&files, &floors(&[("b.rs", 0.0)]), &BTreeSet::new()),
            Lines { covered: 9, count: 10 }
        );
        assert_eq!(
            counted_total(&files, &floors(&[("b.rs", 50.0)]), &BTreeSet::new()),
            Lines { covered: 16, count: 20 }
        );
    }

    #[test]
    fn the_total_floor_applies_without_changed_files() {
        let (files, total) = read(&report(), "/w").unwrap();
        assert_eq!(
            check(&files, total, &[], &floors(&[(TOTAL, 80.0)]), &BTreeSet::new()),
            Vec::<String>::new()
        );
        assert_eq!(
            check(&files, total, &[], &floors(&[(TOTAL, 80.1)]), &BTreeSet::new()),
            vec!["workspace: 80.0 % of lines is below the floor 80.1 %".to_owned()]
        );
    }

    const MODELS: &str = "use laravel::model::model;\nuse laravel::time::Timestamp;\n\n/// A level.\n#[model(table = \"org_unit_kinds\")]\npub struct OrgUnitKind {\n    pub id: u64,\n    #[default]\n    pub isolated: bool,\n    pub parent_id: Option<u64>,\n    pub created_at: Timestamp,\n}\n";

    #[test]
    fn a_file_of_model_structs_is_model_only() {
        assert!(is_model_only(MODELS));
        assert!(is_model_only(
            &std::fs::read_to_string("../../src/org/models.rs").unwrap()
        ));
    }

    #[test]
    fn logic_or_a_missing_model_is_not_model_only() {
        assert!(!is_model_only(""), "no #[model] at all");
        assert!(
            !is_model_only("pub struct A {\n    pub id: u64,\n}\n"),
            "a struct without #[model]"
        );
        for extra in [
            "fn helper() -> u64 { 1 }",
            "impl OrgUnitKind {",
            "    let x = 1;",
            "pub fn f() {}",
            "pub struct Bad { pub id: u64 }",
            "pub id: u64 = 3,",
            "#[derive(Debug)]",
            "static X: u64 = 1;",
            "use a::b",
        ] {
            assert!(!is_model_only(&format!("{MODELS}{extra}\n")), "{extra}");
        }
        assert!(
            !is_model_only(&std::fs::read_to_string("../../src/models/user.rs").unwrap()),
            "factory code"
        );
    }

    #[test]
    fn a_struct_header_has_a_plain_name() {
        assert!(is_struct_header("pub struct Org_Unit2 {"));
        assert!(!is_struct_header("pub struct  {"), "no name");
        assert!(!is_struct_header("pub struct Org<T> {"), "generic");
        assert!(!is_struct_header("pub struct Org-Unit {"), "not an identifier");
    }

    #[test]
    fn exempt_files_are_found_by_their_source() {
        let (files, _) = read(&report(), "/w").unwrap();
        let found = exempt_files(&files, |path| (path == "b.rs").then(|| MODELS.to_owned()));
        assert_eq!(found, BTreeSet::from(["b.rs".to_owned()]));
        assert_eq!(exempt_files(&files, |_| None), BTreeSet::new());
    }

    #[test]
    fn model_only_files_are_exempt_from_both_rules() {
        let (files, total) = read(&report(), "/w").unwrap();
        let exempt = BTreeSet::from(["b.rs".to_owned()]);
        assert_eq!(
            check(&files, total, &["b.rs".to_owned()], &floors(&[]), &exempt),
            Vec::<String>::new()
        );
        assert_eq!(
            counted_total(&files, &floors(&[]), &exempt),
            Lines { covered: 9, count: 10 }
        );
    }

    #[test]
    fn a_short_straight_wrapper_is_thin() {
        let wrapper = "//! A command.\n\nuse crate::log;\n\npub fn run(args: &[String]) -> Result<(), Vec<String>> {\n    let text = read(args)?;\n    log::check(&text)\n}\n";
        assert!(is_thin_wrapper(wrapper));
        assert!(is_thin_wrapper(
            &std::fs::read_to_string("src/commands/check_log.rs").unwrap()
        ));
    }

    #[test]
    fn a_trait_impl_header_is_no_loop() {
        assert!(is_thin_wrapper("impl Host for System {\n    fn a(&self) {}\n}\n"));
        assert!(is_thin_wrapper("impl<T> Host for Box<T> {}\n"));
        assert!(!is_thin_wrapper(
            "impl Host for System {\n    fn a(&self) { for x in y {} }\n}\n"
        ));
        assert!(is_thin_wrapper(
            &std::fs::read_to_string("src/culprit/shell.rs").unwrap()
        ));
    }

    #[test]
    fn branches_loops_unsafe_or_length_are_not_thin() {
        for body in [
            "if a { b }",
            "} else {",
            "match x {",
            "for x in y {",
            "while a {",
            "loop {",
            "unsafe { f() }",
        ] {
            assert!(!is_thin_wrapper(&format!("fn f() {{\n{body}\n}}\n")), "{body}");
        }
        assert!(
            is_thin_wrapper("fn f() {\n    let iffy = notif();\n}\n"),
            "words only match whole"
        );
        let long = "let a = 1;\n".repeat(THIN_WRAPPER_LINES + 1);
        assert!(!is_thin_wrapper(&long));
        let comments = "// note\n".repeat(100);
        assert!(is_thin_wrapper(&comments));
        assert!(!is_thin_wrapper(
            &std::fs::read_to_string("src/commands/coverage_gate.rs").unwrap()
        ));
    }

    #[test]
    fn only_wrapper_paths_use_the_thin_wrapper_exemption() {
        assert!(is_wrapper_path("crates/xtask/src/commands/check_log.rs"));
        assert!(is_wrapper_path("crates/xtask/src/queue/shell.rs"));
        assert!(!is_wrapper_path("src/http/handlers/search.rs"));
        assert!(!is_wrapper_path("crates/xtask/src/myshell.rs"));
        let files: BTreeMap<String, Lines> = ["src/h.rs", "crates/xtask/src/commands/c.rs", "x/shell.rs"]
            .into_iter()
            .map(|path| (path.to_owned(), Lines::default()))
            .collect();
        let thin = "fn run() {\n    call();\n}\n";
        let found = exempt_files(&files, |_| Some(thin.to_owned()));
        assert_eq!(
            found,
            BTreeSet::from(["crates/xtask/src/commands/c.rs".to_owned(), "x/shell.rs".to_owned()])
        );
    }
}
