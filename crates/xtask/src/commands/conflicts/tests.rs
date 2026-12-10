use super::*;

fn pr(number: u64, created_at: &str, draft: bool) -> Pr {
    Pr {
        number,
        created_at: created_at.to_owned(),
        draft,
    }
}

fn conflict(a: u64, b: u64, files: &[&str]) -> Conflict {
    Conflict {
        a,
        b,
        files: files.iter().map(|&f| f.to_owned()).collect(),
    }
}

fn config(max_pairs: usize, hotspots: &[&str]) -> Config {
    Config {
        max_pairs,
        hotspots: hotspots.iter().map(|&h| h.to_owned()).collect(),
    }
}

#[test]
fn config_is_read() {
    let text = "# ratchet\nmax-pairs 3\n\nhotspot Cargo.lock  # generated\nhotspot okf/log/\n";
    assert_eq!(parse_config(text), Ok(config(3, &["Cargo.lock", "okf/log/"])));
}

#[test]
fn bad_config_fails_with_line() {
    assert_eq!(parse_config("hotspot a\n"), Err("no `max-pairs <n>` line".to_owned()));
    assert!(parse_config("max-pairs x\n").unwrap_err().starts_with("line 1"));
    assert!(
        parse_config("max-pairs 1\nmax-pairs 2\n")
            .unwrap_err()
            .starts_with("line 2")
    );
    assert!(
        parse_config("max-pairs 1\nhotspot a b\n")
            .unwrap_err()
            .starts_with("line 2")
    );
    assert!(parse_config("max-pairs 1\nwhat a\n").is_err());
}

#[test]
fn hotspot_covers_file_or_directory() {
    let config = config(0, &["Cargo.lock", "okf/log/"]);
    assert!(config.is_hotspot("Cargo.lock"));
    assert!(config.is_hotspot("okf/log/x.md"));
    assert!(!config.is_hotspot("okf/logbook.md"));
    assert!(!config.is_hotspot("crates/Cargo.lock"));
}

#[test]
fn only_files_both_pull_requests_edit_count() {
    let strings = |files: &[&str]| files.iter().map(|&f| f.to_owned()).collect::<Vec<_>>();
    let found = strings(&["crates/core/src/lib.rs", "coverage-floors.txt"]);
    let older = strings(&["crates/core/src/lib.rs", "coverage-floors.txt"]);
    let newer = strings(&["coverage-floors.txt", "ci.yml"]);
    assert_eq!(
        own_edits(found.clone(), &older, &newer),
        strings(&["coverage-floors.txt"])
    );
    assert_eq!(own_edits(found, &newer, &[]), Vec::<String>::new());
}

#[test]
fn merge_tree_output_is_read() {
    assert_eq!(conflicted_files("abc123\nb.rs\na.rs\nb.rs\n\n"), vec!["a.rs", "b.rs"]);
    assert_eq!(conflicted_files("abc123\n"), Vec::<String>::new());
}

#[test]
fn newer_pr_fails_on_conflict_with_older_ready_pr() {
    let prs = [
        pr(4, "2026-12-08T10:00:00Z", false),
        pr(9, "2026-12-08T11:00:00Z", false),
    ];
    let conflicts = [conflict(4, 9, &["src/app.rs", "Cargo.lock"])];
    let config = config(0, &["Cargo.lock"]);
    let newer = failures(9, &prs, &conflicts, &config);
    assert_eq!(newer.len(), 1);
    assert!(newer[0].starts_with("#9 conflicts with the older #4 in src/app.rs"));
    assert_eq!(failures(4, &prs, &conflicts, &config), Vec::<String>::new());
}

#[test]
fn draft_or_unrelated_or_unknown_pr_does_not_fail() {
    let prs = [
        pr(4, "2026-12-08T10:00:00Z", true),
        pr(5, "2026-12-08T10:30:00Z", false),
        pr(9, "2026-12-08T11:00:00Z", false),
    ];
    let conflicts = [conflict(4, 9, &["a.rs"]), conflict(4, 5, &["b.rs"])];
    assert_eq!(failures(9, &prs, &conflicts, &config(0, &[])), Vec::<String>::new());
    assert_eq!(failures(77, &prs, &conflicts, &config(0, &[])), Vec::<String>::new());
}

#[test]
fn age_ties_go_by_number_and_side_does_not_matter() {
    let prs = [
        pr(3, "2026-12-08T10:00:00Z", false),
        pr(8, "2026-12-08T10:00:00Z", false),
    ];
    let conflicts = [conflict(8, 3, &["a.rs"])];
    assert_eq!(failures(8, &prs, &conflicts, &config(0, &[])).len(), 1);
    assert_eq!(failures(3, &prs, &conflicts, &config(0, &[])), Vec::<String>::new());
    assert!(!is_older(&prs[0], &prs[0]), "a pull request is not older than itself");
}

#[test]
fn files_are_counted_most_often_first() {
    let conflicts = [
        conflict(1, 2, &["b", "a"]),
        conflict(1, 3, &["b"]),
        conflict(2, 3, &["c"]),
    ];
    assert_eq!(
        file_counts(&conflicts),
        vec![("b".to_owned(), 2), ("a".to_owned(), 1), ("c".to_owned(), 1)]
    );
}

#[test]
fn notes_tell_ratchet_and_stale_hotspots() {
    let conflicts = [conflict(1, 2, &["a"]), conflict(1, 3, &["okf/log/x.md"])];
    assert_eq!(
        notes(&conflicts, &config(1, &["okf/log/", "gone"])),
        vec![
            "2 conflicting pairs, above max-pairs 1: find the shared file below and apply a pattern",
            "hotspot gone conflicts nowhere now",
        ]
    );
    assert_eq!(
        notes(&conflicts, &config(5, &[])),
        vec!["2 conflicting pairs: max-pairs can go down to 2"]
    );
    assert_eq!(notes(&conflicts, &config(2, &["a"])), Vec::<String>::new());
}

#[test]
fn report_lists_pairs_files_and_findings() {
    let prs = [pr(1, "t1", false), pr(2, "t2", false), pr(3, "t3", false)];
    let conflicts = [conflict(1, 2, &["a", "Cargo.lock"])];
    let report = render(&prs, &conflicts, &config(1, &["Cargo.lock"]), &["boom".to_owned()]);
    assert!(report.contains("1 of 3 pairs conflict (max-pairs 1); optimum 0."));
    assert!(report.contains("| #1 × #2 | a, Cargo.lock |"));
    assert!(report.contains("| Cargo.lock | 1 | yes |"));
    assert!(report.contains("| a | 1 |  |"));
    assert!(report.ends_with("- boom\n"));
    let empty = render(&[], &[], &config(0, &[]), &[]);
    assert_eq!(
        empty,
        "## Merge conflicts between open pull requests\n\n0 of 0 pairs conflict (max-pairs 0); optimum 0.\n\n"
    );
}
