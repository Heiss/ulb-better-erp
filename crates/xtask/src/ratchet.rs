//! `cargo xtask ratchet <base> <head>`: a floors file (`<path> <percent>`
//! lines, as `coverage-floors.txt` and `mutation-floors.txt`) only rises.
//! A lowered floor fails unless the pull request carries the label
//! `owner-review` (checked by CI, `okf/ops/ci.md`). A removed floor fails
//! only when it loosens: the `TOTAL` line, or a floor above the default that
//! a file without a line must reach. Removing a floor below the default
//! (a renamed or tested file) makes the file stricter.

use std::collections::BTreeMap;

use crate::mutation::DEFAULT_FLOOR;

/// One line per floor that the head lowers or removes.
#[must_use]
pub fn check(base: &BTreeMap<String, f64>, head: &BTreeMap<String, f64>) -> Vec<String> {
    base.iter()
        .filter_map(|(path, &old)| match head.get(path) {
            None if path == "TOTAL" || old > DEFAULT_FLOOR => Some(format!("{path}: floor {old:.1} % removed")),
            Some(&new) if new < old => Some(format!("{path}: floor lowered from {old:.1} % to {new:.1} %")),
            None | Some(_) => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn floors(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), *v)).collect()
    }

    #[test]
    fn raised_equal_and_new_floors_pass() {
        let base = floors(&[("a", 80.0), ("b", 70.0)]);
        assert_eq!(
            check(&base, &floors(&[("a", 80.0), ("b", 75.0), ("c", 10.0)])),
            Vec::<String>::new()
        );
    }

    #[test]
    fn lowered_and_loosening_removed_floors_fail() {
        let base = floors(&[("a", 80.0), ("b", 70.0), ("c", 90.0), ("d", 80.0), ("TOTAL", 10.0)]);
        assert_eq!(
            check(&base, &floors(&[("a", 79.9)])),
            vec![
                "TOTAL: floor 10.0 % removed".to_owned(),
                "a: floor lowered from 80.0 % to 79.9 %".to_owned(),
                "c: floor 90.0 % removed".to_owned(),
            ]
        );
    }
}
