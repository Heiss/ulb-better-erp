//! `cargo xtask ratchet <base> <head>`: a floors file (`<path> <percent>`
//! lines, as `coverage-floors.txt` and `mutation-floors.txt`) only rises.
//! A lowered floor fails unless the pull request carries the label
//! `owner-review` (checked by CI, `okf/ops/ci.md`). A file without a line
//! has the default floor, so a new line below the default is a lowering
//! too, and removing a line below the default is a raise.

use std::collections::BTreeMap;

/// Floor of a path without a line, in percent (both floors files).
pub const DEFAULT_FLOOR: f64 = 80.0;

/// One line per floor that the head lowers; in `strict` mode a missing
/// line counts as [`DEFAULT_FLOOR`].
#[must_use]
pub fn check(base: &BTreeMap<String, f64>, head: &BTreeMap<String, f64>, strict: bool) -> Vec<String> {
    let removed = base
        .iter()
        .filter(|&(path, &old)| !head.contains_key(path) && (!strict || old > DEFAULT_FLOOR))
        .map(|(path, old)| format!("{path}: floor {old:.1} % removed"));
    let lowered = head.iter().filter_map(|(path, &new)| {
        let old = base.get(path).copied().or(strict.then_some(DEFAULT_FLOOR))?;
        (new < old).then(|| format!("{path}: floor lowered from {old:.1} % to {new:.1} %"))
    });
    removed.chain(lowered).collect()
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
            check(
                &base,
                &floors(&[("a", 80.0), ("b", 75.0), ("c", 90.0), ("d", 80.0)]),
                true
            ),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_new_exception_below_the_default_is_a_lowering() {
        assert_eq!(
            check(&floors(&[]), &floors(&[("c", 0.0)]), true),
            vec!["c: floor lowered from 80.0 % to 0.0 %".to_owned()]
        );
    }

    #[test]
    fn removing_an_exception_raises_it_to_the_default() {
        assert_eq!(
            check(&floors(&[("c", 0.0), ("d", 80.0)]), &floors(&[]), true),
            Vec::<String>::new()
        );
    }

    #[test]
    fn without_strict_mode_new_lines_are_free_and_removals_fail() {
        assert_eq!(check(&floors(&[]), &floors(&[("c", 0.0)]), false), Vec::<String>::new());
        assert_eq!(
            check(&floors(&[("c", 0.0)]), &floors(&[]), false),
            vec!["c: floor 0.0 % removed".to_owned()]
        );
    }

    #[test]
    fn lowered_and_removed_floors_fail() {
        let base = floors(&[("a", 80.0), ("b", 70.0), ("TOTAL", 83.0)]);
        assert_eq!(
            check(&base, &floors(&[("a", 79.9), ("b", 69.0)]), true),
            vec![
                "TOTAL: floor 83.0 % removed".to_owned(),
                "a: floor lowered from 80.0 % to 79.9 %".to_owned(),
                "b: floor lowered from 70.0 % to 69.0 %".to_owned()
            ]
        );
    }
}
