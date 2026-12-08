//! `cargo xtask mutation-gate`: per-file floors of the mutation score from a
//! cargo-mutants report (`mutants.out/outcomes.json`).
//!
//! Score of a file = caught / (caught + missed + timeout); unviable mutants
//! do not count. A file without a line in `mutation-floors.txt` must reach
//! [`DEFAULT_FLOOR`]. Floors are raised from a full CI report, never lowered
//! by hand (`okf/ops/ci.md`).

use std::collections::BTreeMap;

use serde_json::Value;

/// Floor of a file that has no line in the floors file, in percent.
pub const DEFAULT_FLOOR: f64 = 80.0;

/// Caught and counted mutants of one file.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Tally {
    /// Mutants the tests caught.
    pub caught: u32,
    /// Mutants that count: caught, missed and timed out.
    pub counted: u32,
}

impl Tally {
    /// Score in percent; a file without counted mutants scores 100.
    #[must_use]
    pub fn score(self) -> f64 {
        if self.counted == 0 {
            100.0
        } else {
            f64::from(self.caught) * 100.0 / f64::from(self.counted)
        }
    }
}

/// Tallies the outcomes of a cargo-mutants report per file.
///
/// # Errors
///
/// Fails when the report has no `outcomes` list.
pub fn tally(report: &Value) -> Result<BTreeMap<String, Tally>, String> {
    let outcomes = report["outcomes"].as_array().ok_or("report has no `outcomes` list")?;
    let mut files: BTreeMap<String, Tally> = BTreeMap::new();
    for outcome in outcomes {
        let Some(file) = outcome["scenario"]["Mutant"]["file"].as_str() else {
            continue; // the baseline scenario
        };
        let entry = files.entry(file.to_owned()).or_default();
        match outcome["summary"].as_str() {
            Some("CaughtMutant") => {
                entry.caught += 1;
                entry.counted += 1;
            }
            Some("MissedMutant" | "Timeout") => entry.counted += 1,
            _ => {}
        }
    }
    Ok(files)
}

/// Reads `mutation-floors.txt`: `<path> <percent>` per line, `#` comments.
///
/// # Errors
///
/// Fails on a line that is not `<path> <number>`.
pub fn parse_floors(text: &str) -> Result<BTreeMap<String, f64>, String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| {
            let (path, value) = line
                .split_once(char::is_whitespace)
                .ok_or_else(|| format!("`{line}`: expected `<path> <percent>`"))?;
            let floor = value
                .trim()
                .parse::<f64>()
                .map_err(|_| format!("`{line}`: `{}` is not a number", value.trim()))?;
            Ok((path.to_owned(), floor))
        })
        .collect()
}

/// Compares the tallies with the floors; returns one line per failing file.
#[must_use]
pub fn check(files: &BTreeMap<String, Tally>, floors: &BTreeMap<String, f64>) -> Vec<String> {
    files
        .iter()
        .filter_map(|(path, tally)| {
            let floor = floors.get(path).copied().unwrap_or(DEFAULT_FLOOR);
            let score = tally.score();
            (score < floor).then(|| {
                format!(
                    "{path}: {score:.1} % ({} of {}) is below the floor {floor:.1} %",
                    tally.caught, tally.counted
                )
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn outcome(file: &str, summary: &str) -> Value {
        json!({"scenario": {"Mutant": {"file": file}}, "summary": summary})
    }

    #[test]
    fn tally_counts_per_file_and_ignores_baseline_and_unviable() {
        let report = json!({"outcomes": [
            {"scenario": "Baseline", "summary": "Success"},
            outcome("a.rs", "CaughtMutant"),
            outcome("a.rs", "MissedMutant"),
            outcome("a.rs", "Timeout"),
            outcome("a.rs", "Unviable"),
            outcome("b.rs", "CaughtMutant"),
        ]});
        let files = tally(&report).unwrap();
        assert_eq!(files["a.rs"], Tally { caught: 1, counted: 3 });
        assert_eq!(files["b.rs"], Tally { caught: 1, counted: 1 });
        assert_eq!(files.len(), 2);
    }

    #[test]
    fn tally_rejects_a_report_without_outcomes() {
        assert!(tally(&json!({})).is_err());
    }

    #[test]
    fn score_is_a_percentage() {
        assert!((Tally { caught: 4, counted: 5 }.score() - 80.0).abs() < f64::EPSILON);
        assert!((Tally::default().score() - 100.0).abs() < f64::EPSILON);
    }

    #[test]
    fn floors_parse_with_comments_and_blank_lines() {
        let floors = parse_floors("# comment\n\ncrates/core/src/bundle.rs 92.5\n").unwrap();
        assert_eq!(floors.get("crates/core/src/bundle.rs"), Some(&92.5));
        assert_eq!(floors.len(), 1);
        assert!(parse_floors("lonely").is_err());
        assert!(parse_floors("a.rs high").is_err());
    }

    #[test]
    fn check_uses_listed_floor_or_default() {
        let files = BTreeMap::from([
            ("low.rs".to_owned(), Tally { caught: 3, counted: 4 }),
            ("edge.rs".to_owned(), Tally { caught: 4, counted: 5 }),
            ("listed.rs".to_owned(), Tally { caught: 9, counted: 10 }),
        ]);
        let floors = BTreeMap::from([("listed.rs".to_owned(), 95.0)]);
        assert_eq!(
            check(&files, &floors),
            vec![
                "listed.rs: 90.0 % (9 of 10) is below the floor 95.0 %",
                "low.rs: 75.0 % (3 of 4) is below the floor 80.0 %",
            ]
        );
    }
}
