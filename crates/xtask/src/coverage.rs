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

/// The files of the report whose source (read with `source`) is model-only.
pub fn model_only_files(files: &BTreeMap<String, Lines>, source: impl Fn(&str) -> Option<String>) -> BTreeSet<String> {
    files
        .keys()
        .filter(|path| {
            std::path::Path::new(path).extension().is_some_and(|ext| ext == "rs")
                && source(path).is_some_and(|text| is_model_only(&text))
        })
        .cloned()
        .collect()
}

/// Whether `path` matches a floor pattern: segments split at `/`, `**`
/// stands for any number of segments, `*` for any text inside a segment.
#[must_use]
pub fn glob_match(pattern: &str, path: &str) -> bool {
    let pattern: Vec<&str> = pattern.split('/').collect();
    let path: Vec<&str> = path.split('/').collect();
    match_segments(&pattern, &path)
}

fn match_segments(pattern: &[&str], path: &[&str]) -> bool {
    match pattern.split_first() {
        None => path.is_empty(),
        Some((&"**", rest)) => (0..=path.len()).any(|skip| match_segments(rest, &path[skip..])),
        Some((first, rest)) => path
            .split_first()
            .is_some_and(|(segment, tail)| match_segment(first, segment) && match_segments(rest, tail)),
    }
}

fn match_segment(pattern: &str, segment: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == segment,
        Some((head, tail)) => segment.strip_prefix(head).is_some_and(|rest| {
            (0..=rest.len()).any(|skip| rest.is_char_boundary(skip) && match_segment(tail, &rest[skip..]))
        }),
    }
}

/// The floor of a file: its exact line, else the longest matching pattern
/// line (a key with `*`), else `None` (the default applies).
#[must_use]
pub fn floor_for(path: &str, floors: &BTreeMap<String, f64>) -> Option<f64> {
    floors.get(path).copied().or_else(|| {
        floors
            .iter()
            .filter(|(pattern, _)| pattern.contains('*') && glob_match(pattern, path))
            .max_by_key(|(pattern, _)| pattern.len())
            .map(|(_, floor)| *floor)
    })
}

/// The workspace total without the files listed at a floor of 0 (entry
/// points and thin shells, tested by other jobs or through fakes) and
/// without the model-only files in `exempt`.
#[must_use]
pub fn counted_total(
    files: &BTreeMap<String, Lines>,
    floors: &BTreeMap<String, f64>,
    exempt: &BTreeSet<String>,
) -> Lines {
    files
        .iter()
        .filter(|(path, _)| !exempt.contains(*path) && floor_for(path, floors).is_none_or(|floor| floor > 0.0))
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
            let floor = floor_for(path, floors).unwrap_or(DEFAULT_FLOOR);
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
    fn model_only_files_are_found_by_their_source() {
        let (files, _) = read(&report(), "/w").unwrap();
        let found = model_only_files(&files, |path| (path == "b.rs").then(|| MODELS.to_owned()));
        assert_eq!(found, BTreeSet::from(["b.rs".to_owned()]));
        assert_eq!(model_only_files(&files, |_| None), BTreeSet::new());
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
    fn patterns_match_segments() {
        let cases = [
            ("**/shell.rs", "shell.rs", true),
            ("**/shell.rs", "crates/xtask/src/queue/shell.rs", true),
            ("**/shell.rs", "crates/xtask/src/queue/shell.rs.bak", false),
            ("**/shell.rs", "crates/xtask/src/myshell.rs", false),
            (
                "crates/xtask/src/commands/*.rs",
                "crates/xtask/src/commands/queue.rs",
                true,
            ),
            (
                "crates/xtask/src/commands/*.rs",
                "crates/xtask/src/commands/conflicts/mod.rs",
                false,
            ),
            (
                "crates/xtask/src/commands/*.rs",
                "crates/xtask/src/commands/queue.txt",
                false,
            ),
            ("a/*x*/b", "a/1x2/b", true),
            ("a/b", "a/b/c", false),
            ("a/b/c", "a/b", false),
        ];
        for (pattern, path, expected) in cases {
            assert_eq!(glob_match(pattern, path), expected, "{pattern} vs {path}");
        }
    }

    #[test]
    fn exact_lines_win_over_patterns_and_longer_patterns_win() {
        let floors = floors(&[
            ("**/shell.rs", 0.0),
            ("src/**/shell.rs", 50.0),
            ("src/x/shell.rs", 90.0),
        ]);
        assert_eq!(floor_for("src/x/shell.rs", &floors), Some(90.0));
        assert_eq!(floor_for("src/y/shell.rs", &floors), Some(50.0));
        assert_eq!(floor_for("crates/shell.rs", &floors), Some(0.0));
        assert_eq!(floor_for("crates/other.rs", &floors), None);
    }

    #[test]
    fn patterns_apply_to_the_gate_and_the_total() {
        let (files, total) = read(&report(), "/w").unwrap();
        let floors = floors(&[("b*.rs", 0.0)]);
        assert_eq!(
            check(&files, total, &["b.rs".to_owned()], &floors, &BTreeSet::new()),
            Vec::<String>::new()
        );
        assert_eq!(
            counted_total(&files, &floors, &BTreeSet::new()),
            Lines { covered: 9, count: 10 }
        );
    }
}
