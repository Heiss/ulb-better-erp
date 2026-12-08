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
//! Floors live in `coverage-floors.txt` (`<path> <percent>`, `TOTAL
//! <percent>`) and are only raised; `cargo xtask ratchet` rejects a lowered
//! floor (`okf/ops/ci.md`).

use std::collections::BTreeMap;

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

/// The floor of `path`: its own line, else the first glob line that matches
/// it (`*`, `**/`, as in `.cargo/mutants.toml`), else none. Globs let a
/// pattern such as `crates/xtask/src/commands/*.rs 0` cover new files without
/// an edit of the shared floors file.
#[must_use]
pub fn floor_of(floors: &BTreeMap<String, f64>, path: &str) -> Option<f64> {
    floors.get(path).copied().or_else(|| {
        floors
            .iter()
            .find(|(glob, _)| glob.contains('*') && crate::mutation_files::matches(glob, path))
            .map(|(_, floor)| *floor)
    })
}

/// The workspace total without the files listed at a floor of 0 (entry
/// points and thin shells, tested by other jobs or through fakes).
#[must_use]
pub fn counted_total(files: &BTreeMap<String, Lines>, floors: &BTreeMap<String, f64>) -> Lines {
    files
        .iter()
        .filter(|(path, _)| floor_of(floors, path).is_none_or(|floor| floor > 0.0))
        .fold(Lines::default(), |sum, (_, lines)| Lines {
            covered: sum.covered + lines.covered,
            count: sum.count + lines.count,
        })
}

/// One line per failing changed file and for a failing total.
#[must_use]
pub fn check(
    files: &BTreeMap<String, Lines>,
    total: Lines,
    changed: &[String],
    floors: &BTreeMap<String, f64>,
) -> Vec<String> {
    let mut problems: Vec<String> = changed
        .iter()
        .filter_map(|path| {
            let lines = files.get(path)?;
            let floor = floor_of(floors, path).unwrap_or(DEFAULT_FLOOR);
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
        assert_eq!(check(&files, total, &["a.rs".to_owned()], &none), Vec::<String>::new());
        let failing = check(&files, total, &["b.rs".to_owned(), "gone.rs".to_owned()], &none);
        assert_eq!(
            failing,
            vec!["b.rs: 70.0 % of lines (7 of 10) is below the floor 80.0 %".to_owned()]
        );
        assert_eq!(check(&files, total, &[], &none), Vec::<String>::new());
    }

    #[test]
    fn a_listed_floor_wins_and_equal_passes() {
        let (files, total) = read(&report(), "/w").unwrap();
        assert_eq!(
            check(&files, total, &["b.rs".to_owned()], &floors(&[("b.rs", 70.0)])),
            Vec::<String>::new()
        );
        assert_eq!(
            check(&files, total, &["a.rs".to_owned()], &floors(&[("a.rs", 95.0)])).len(),
            1
        );
    }

    #[test]
    fn the_counted_total_leaves_out_files_at_floor_zero() {
        let (files, _) = read(&report(), "/w").unwrap();
        assert_eq!(counted_total(&files, &floors(&[])), Lines { covered: 16, count: 20 });
        assert_eq!(
            counted_total(&files, &floors(&[("b.rs", 0.0)])),
            Lines { covered: 9, count: 10 }
        );
        assert_eq!(
            counted_total(&files, &floors(&[("b.rs", 50.0)])),
            Lines { covered: 16, count: 20 }
        );
    }

    #[test]
    fn the_total_floor_applies_without_changed_files() {
        let (files, total) = read(&report(), "/w").unwrap();
        assert_eq!(
            check(&files, total, &[], &floors(&[(TOTAL, 80.0)])),
            Vec::<String>::new()
        );
        assert_eq!(
            check(&files, total, &[], &floors(&[(TOTAL, 80.1)])),
            vec!["workspace: 80.0 % of lines is below the floor 80.1 %".to_owned()]
        );
    }

    #[test]
    fn glob_floors_cover_new_files_and_exact_lines_win() {
        let floors = floors(&[("a/*.rs", 0.0), ("a/x.rs", 90.0), ("**/shell.rs", 10.0)]);
        assert_eq!(floor_of(&floors, "a/x.rs"), Some(90.0));
        assert_eq!(floor_of(&floors, "a/y.rs"), Some(0.0));
        assert_eq!(floor_of(&floors, "b/c/shell.rs"), Some(10.0));
        assert_eq!(floor_of(&floors, "a/b/y.rs"), None);
    }
}
