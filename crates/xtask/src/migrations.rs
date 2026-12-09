//! `cargo xtask check-migrations`: the migration rules MIG-01 to MIG-04 of
//! `okf/ops/migrations.md`, ported from nova-imperium's job "Migrations
//! append-only". Pure functions; `commands/check_migrations.rs` reads git.

use std::collections::BTreeMap;

/// The directory of the application's migrations.
pub const DIR: &str = "database/migrations";

/// Migrations of the framework skeleton, released with their own layout;
/// they keep their IDs although the date is not a real one.
pub const KNOWN: [&str; 3] = [
    "0001_01_01_000000_create_users_table",
    "0001_01_01_000001_create_cache_table",
    "0001_01_01_000002_create_jobs_table",
];

/// Longest name after the time stamp.
pub const MAX_NAME: usize = 64;

/// Migration ID (file stem) to file content.
pub type Set = BTreeMap<String, String>;

/// The ID of a migration file name in `DIR`: its stem; `None` for other files.
#[must_use]
pub fn id_of(file_name: &str) -> Option<&str> {
    file_name.strip_suffix(".rs")
}

/// Checks the form `YYYY_MM_DD_HHMMSS_<name>` (MIG-01); `None` when valid.
#[must_use]
pub fn check_id(id: &str) -> Option<String> {
    if KNOWN.contains(&id) {
        return None;
    }
    let bad = |why: &str| Some(format!("{id}: {why} (MIG-01: YYYY_MM_DD_HHMMSS_<name>, UTC)"));
    let parts: Vec<&str> = id.splitn(5, '_').collect();
    let [year, month, day, time, name] = parts.as_slice() else {
        return bad("not an ID");
    };
    let digits = |part: &str, len: usize| part.len() == len && part.bytes().all(|byte| byte.is_ascii_digit());
    if !(digits(year, 4) && digits(month, 2) && digits(day, 2) && digits(time, 6)) {
        return bad("the time stamp is not YYYY_MM_DD_HHMMSS");
    }
    let number = |part: &str| part.parse::<u32>().unwrap_or(u32::MAX);
    let (year, month, day) = (number(year), number(month), number(day));
    let (hour, minute, second) = (number(&time[..2]), number(&time[2..4]), number(&time[4..]));
    if year < 2026 || !(1..=12).contains(&month) || day == 0 || day > days_in(year, month) {
        return bad("the date does not exist");
    }
    if hour > 23 || minute > 59 || second > 59 {
        return bad("the time does not exist");
    }
    let name_ok = !name.is_empty()
        && name.len() <= MAX_NAME
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        && !name.starts_with('_')
        && !name.ends_with('_');
    if !name_ok {
        return bad("the name is not 1 to 64 of a-z, 0-9 and inner `_`");
    }
    None
}

fn days_in(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The last release: the highest `CalVer` tag among `tags` (version order,
/// not text order); `None` when there is none.
#[must_use]
pub fn last_release(tags: &[String]) -> Option<&str> {
    tags.iter()
        .filter_map(|tag| crate::release::parse_version(tag).map(|version| (version, tag.as_str())))
        .max()
        .map(|(_, tag)| tag)
}

/// What the check compares.
#[derive(Debug)]
pub struct Input<'a> {
    /// Migrations of the working tree.
    pub current: &'a Set,
    /// Migrations of the base (merge base with `main`), if known.
    pub base: Option<&'a Set>,
    /// The last release tag and its migrations, if there is a release.
    pub release: Option<(&'a str, &'a Set)>,
    /// The branch is a `hotfix/**` branch.
    pub hotfix: bool,
}

/// Checks MIG-01 to MIG-04; returns the problems, each naming its migration.
#[must_use]
pub fn check(input: &Input<'_>) -> Vec<String> {
    let current = input.current;
    let mut problems: Vec<String> = current.keys().filter_map(|id| check_id(id)).collect();
    let mut stable = |set: &Set, of: &str| {
        for (id, text) in set {
            match current.get(id) {
                None => problems.push(format!(
                    "{id}: is on {of} and was removed or renamed; migrations are append-only (MIG-02)"
                )),
                Some(now) if now != text => problems.push(format!(
                    "{id}: is on {of} and must not change any more; add a new migration instead (MIG-02)"
                )),
                Some(_) => {}
            }
        }
    };
    if let Some(base) = input.base {
        stable(base, "the base");
    }
    if let Some((tag, released)) = input.release {
        stable(released, &format!("release {tag}"));
        if let Some(newest) = released.keys().max() {
            let on_base = |id: &String| input.base.is_some_and(|base| base.contains_key(id));
            for id in current.keys().filter(|id| !released.contains_key(*id) && !on_base(id)) {
                if id.as_str() <= newest.as_str() {
                    problems.push(format!(
                        "{id}: is new but sorts before {newest} of release {tag}; give it the current UTC time (MIG-03)"
                    ));
                }
            }
        }
    }
    if input.hotfix {
        let before = |id: &String| {
            input.base.is_some_and(|base| base.contains_key(id))
                || input.release.is_some_and(|(_, released)| released.contains_key(id))
        };
        for id in current.keys().filter(|id| !before(id)) {
            problems.push(format!("{id}: a hotfix brings no new migration (MIG-04)"));
        }
    }
    problems.sort();
    problems.dedup();
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    fn only(current: &Set) -> Input<'_> {
        Input {
            current,
            base: None,
            release: None,
            hotfix: false,
        }
    }

    fn set(items: &[(&str, &str)]) -> Set {
        items
            .iter()
            .map(|(id, text)| ((*id).to_owned(), (*text).to_owned()))
            .collect()
    }

    const A: &str = "2026_12_08_183000_create_org_tables";
    const B: &str = "2026_12_08_200000_create_roles_tables";
    const C: &str = "2026_12_09_080000_add_reasons";

    #[test]
    fn last_release_is_the_highest_version() {
        let tags: Vec<String> = ["26.12.9", "26.12.10", "v27.1.1", "latest", "26.11.30"]
            .map(str::to_owned)
            .to_vec();
        assert_eq!(last_release(&tags), Some("26.12.10"));
        assert_eq!(last_release(&["x".to_owned()]), None);
        assert_eq!(last_release(&[]), None);
    }

    #[test]
    fn ids_of_files() {
        assert_eq!(id_of("2026_12_08_183000_x.rs"), Some("2026_12_08_183000_x"));
        assert_eq!(id_of("mod.txt"), None);
    }

    #[test]
    fn valid_ids_and_known_exceptions_pass() {
        for id in [
            A,
            B,
            C,
            KNOWN[0],
            KNOWN[2],
            "2028_02_29_235959_a",
            "2026_01_31_000000_a1_b2",
        ] {
            assert_eq!(check_id(id), None, "{id}");
        }
        assert_eq!(check_id(&format!("2026_12_09_080000_{}", "a".repeat(MAX_NAME))), None);
    }

    #[test]
    fn wrong_ids_fail_with_their_reason() {
        let cases = [
            ("create_users", "not an ID"),
            ("2026_12_09_create_x", "the time stamp is not YYYY_MM_DD_HHMMSS"),
            ("2026_12_9_080000_x", "the time stamp is not YYYY_MM_DD_HHMMSS"),
            ("2026_12_09_0800_x", "the time stamp is not YYYY_MM_DD_HHMMSS"),
            ("20x6_12_09_080000_x", "the time stamp is not YYYY_MM_DD_HHMMSS"),
            ("2025_12_09_080000_x", "the date does not exist"),
            ("0001_01_01_000003_x", "the date does not exist"),
            ("2026_13_09_080000_x", "the date does not exist"),
            ("2026_00_09_080000_x", "the date does not exist"),
            ("2026_02_29_080000_x", "the date does not exist"),
            ("2100_02_29_080000_x", "the date does not exist"),
            ("2026_04_31_080000_x", "the date does not exist"),
            ("2026_12_00_080000_x", "the date does not exist"),
            ("2026_12_09_240000_x", "the time does not exist"),
            ("2026_12_09_086000_x", "the time does not exist"),
            ("2026_12_09_080060_x", "the time does not exist"),
            (
                "2026_12_09_080000_",
                "the name is not 1 to 64 of a-z, 0-9 and inner `_`",
            ),
            (
                "2026_12_09_080000_Add",
                "the name is not 1 to 64 of a-z, 0-9 and inner `_`",
            ),
            (
                "2026_12_09_080000_a-b",
                "the name is not 1 to 64 of a-z, 0-9 and inner `_`",
            ),
            (
                "2026_12_09_080000__a",
                "the name is not 1 to 64 of a-z, 0-9 and inner `_`",
            ),
            (
                "2026_12_09_080000_a_",
                "the name is not 1 to 64 of a-z, 0-9 and inner `_`",
            ),
        ];
        for (id, why) in cases {
            assert_eq!(
                check_id(id),
                Some(format!("{id}: {why} (MIG-01: YYYY_MM_DD_HHMMSS_<name>, UTC)")),
                "{id}"
            );
        }
        let long = format!("2026_12_09_080000_{}", "a".repeat(MAX_NAME + 1));
        assert!(check_id(&long).is_some());
    }

    #[test]
    fn unchanged_history_and_new_migrations_pass() {
        let base = set(&[(A, "a"), (B, "b")]);
        let current = set(&[(A, "a"), (B, "b"), (C, "c")]);
        let input = Input {
            current: &current,
            base: Some(&base),
            release: Some(("26.12.1", &base)),
            hotfix: false,
        };
        assert_eq!(check(&input), Vec::<String>::new());
        assert_eq!(
            check(&Input {
                current: &current,
                ..only(&current)
            }),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_changed_or_removed_migration_of_the_base_fails() {
        let base = set(&[(A, "a"), (B, "b")]);
        let current = set(&[(A, "a "), (C, "c")]);
        let input = Input {
            current: &current,
            base: Some(&base),
            ..only(&current)
        };
        assert_eq!(
            check(&input),
            vec![
                format!("{A}: is on the base and must not change any more; add a new migration instead (MIG-02)"),
                format!("{B}: is on the base and was removed or renamed; migrations are append-only (MIG-02)"),
            ]
        );
    }

    #[test]
    fn a_change_of_a_released_migration_fails_even_if_the_base_has_it_changed() {
        let released = set(&[(A, "a")]);
        let current = set(&[(A, "changed on main")]);
        let input = Input {
            current: &current,
            base: Some(&current),
            release: Some(("26.12.1", &released)),
            hotfix: false,
        };
        assert_eq!(
            check(&input),
            vec![format!(
                "{A}: is on release 26.12.1 and must not change any more; add a new migration instead (MIG-02)"
            )]
        );
    }

    #[test]
    fn a_new_migration_must_sort_after_the_last_release() {
        let released = set(&[(B, "b")]);
        let current = set(&[(A, "a"), (B, "b"), (C, "c")]);
        let input = Input {
            current: &current,
            release: Some(("26.12.1", &released)),
            ..only(&current)
        };
        assert_eq!(
            check(&input),
            vec![format!(
                "{A}: is new but sorts before {B} of release 26.12.1; give it the current UTC time (MIG-03)"
            )]
        );
        // The same ID as the release's newest is not newer either.
        let empty = Set::new();
        let input = Input {
            current: &current,
            release: Some(("26.12.1", &empty)),
            ..only(&current)
        };
        assert_eq!(check(&input), Vec::<String>::new());
    }

    #[test]
    fn a_hotfix_brings_no_new_migration() {
        let base = set(&[(A, "a")]);
        let released = set(&[(B, "b")]);
        let current = set(&[(A, "a"), (B, "b"), (C, "c")]);
        let input = Input {
            current: &current,
            base: Some(&base),
            release: Some(("26.12.1", &released)),
            hotfix: true,
        };
        assert_eq!(
            check(&input),
            vec![format!("{C}: a hotfix brings no new migration (MIG-04)")]
        );
        let input = Input {
            current: &current,
            base: None,
            release: None,
            hotfix: true,
        };
        assert_eq!(check(&input).len(), 3);
    }

    #[test]
    fn a_wrong_id_is_reported_once() {
        let current = set(&[("bad", "x")]);
        assert_eq!(
            check(&Input {
                current: &current,
                ..only(&current)
            }),
            vec!["bad: not an ID (MIG-01: YYYY_MM_DD_HHMMSS_<name>, UTC)"]
        );
    }
}
