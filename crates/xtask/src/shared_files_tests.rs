use super::*;

fn config(window: usize, limit: usize, shared: &[&str]) -> Config {
    Config {
        window,
        limit,
        shared: shared.iter().map(|path| (*path).to_owned()).collect(),
    }
}

fn history(merges: &[&[&str]]) -> Vec<Vec<String>> {
    merges
        .iter()
        .map(|merge| merge.iter().map(|path| (*path).to_owned()).collect())
        .collect()
}

fn edits(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|path| (*path).to_owned()).collect()
}

#[test]
fn the_config_reads_window_limit_and_shared_lines() {
    let text = "# comment\nwindow 40\nlimit 5\n\nshared Cargo.lock   # generated\nshared okf/log/\n";
    assert_eq!(parse_config(text), Ok(config(40, 5, &["Cargo.lock", "okf/log/"])));
}

#[test]
fn the_config_refuses_other_lines_and_missing_numbers() {
    assert!(parse_config("window 40\nlimit 5\nhotspot x").is_err());
    assert!(parse_config("window forty\nlimit 5").is_err());
    assert_eq!(parse_config("limit 5"), Err("no `window <n>` line".to_owned()));
    assert_eq!(parse_config("window 4"), Err("no `limit <n>` line".to_owned()));
}

#[test]
fn the_history_keeps_only_edits_per_merge() {
    let text = "commit 1a\n\nM\ta.rs\nA\tnew.rs\nD\tgone.rs\nR100\told.rs\tnew2.rs\ncommit 2b\n\nM\tb.rs\nM\ta.rs\n";
    assert_eq!(parse_history(text), history(&[&["a.rs"], &["b.rs", "a.rs"]]));
    assert_eq!(parse_edits("M\tx.rs\nA\ty.rs\nM\t\n"), edits(&["x.rs"]));
}

#[test]
fn counts_look_at_the_newest_merges_of_the_window_only() {
    let merges = history(&[&["a", "a"], &["a", "b"], &["a"]]);
    let counted = counts(&merges, 2);
    assert_eq!(counted.get("a"), Some(&2));
    assert_eq!(counted.get("b"), Some(&1));
}

#[test]
fn an_edit_fails_once_the_file_passes_the_limit() {
    let merges = history(&[&["list.rs"], &["list.rs"], &["other.rs"]]);
    assert_eq!(
        check(&config(10, 3, &[]), &merges, &edits(&["list.rs"]), None),
        Vec::<String>::new()
    );
    let problems = check(&config(10, 2, &[]), &merges, &edits(&["list.rs", "other.rs"]), None);
    assert_eq!(problems.len(), 1);
    assert!(problems[0].starts_with("list.rs: edited by 2 of the last 10 merges"));
}

#[test]
fn a_listed_file_or_directory_does_not_fail() {
    let merges = history(&[&["okf/log/index.md", "Cargo.lock"], &["okf/log/index.md", "Cargo.lock"]]);
    let listed = config(10, 1, &["Cargo.lock", "okf/log/"]);
    assert_eq!(
        check(&listed, &merges, &edits(&["okf/log/index.md", "Cargo.lock"]), None),
        Vec::<String>::new()
    );
    assert!(!listed.is_shared("okf/logbook.md"));
}

#[test]
fn a_new_line_needs_the_owner() {
    let base = config(40, 5, &["Cargo.lock"]);
    let head = config(40, 5, &["Cargo.lock", "tests/roles.rs"]);
    assert_eq!(new_lines(&base, &head).len(), 1);
    assert_eq!(new_lines(&head, &base), Vec::<String>::new());
}

#[test]
fn a_line_no_merge_needs_any_more_is_reported() {
    let merges = history(&[&["busy.rs", "dir/a.rs"], &["busy.rs", "dir/a.rs"], &["quiet.rs"]]);
    let listed = config(10, 2, &["busy.rs", "quiet.rs", "dir/"]);
    assert_eq!(
        unneeded(&listed, &merges),
        vec!["shared quiet.rs is edited by fewer than 2 of the last merges now".to_owned()]
    );
}

#[test]
fn an_edit_that_does_not_grow_the_file_passes() {
    let merges = history(&[&["list.rs"], &["list.rs"]]);
    let growth = parse_growth("1\t1\tlist.rs\n0\t30\tsplit.rs\n-\t-\timage.png\n3\t1\tgrown.rs\n");
    assert_eq!(growth.get("list.rs"), Some(&0));
    assert_eq!(growth.get("split.rs"), Some(&-30));
    assert_eq!(growth.get("image.png"), Some(&0));
    let limit = config(10, 1, &[]);
    assert_eq!(
        check(&limit, &merges, &edits(&["list.rs"]), Some(&growth)),
        Vec::<String>::new()
    );
    let merges = history(&[&["grown.rs", "unknown.rs"], &["grown.rs", "unknown.rs"]]);
    assert_eq!(
        check(&limit, &merges, &edits(&["grown.rs", "unknown.rs"]), Some(&growth)).len(),
        2
    );
}
