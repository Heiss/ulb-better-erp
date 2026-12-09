//! Rules for the GitHub workflows that a unit test can check.

use std::fs;
use std::path::Path;

/// Labels from the event payload are frozen when the run starts: a re-run
/// after adding a label still misses it, and a `merge_group` event has none.
/// Read them live instead (step "Labels of the pull request, read live").
#[test]
fn no_workflow_reads_labels_from_the_event_payload() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut offenders = Vec::new();
    for entry in fs::read_dir(&folder).expect("workflow folder") {
        let path = entry.expect("entry").path();
        let text = fs::read_to_string(&path).expect("workflow");
        if text.contains("pull_request.labels") {
            offenders.push(path.display().to_string());
        }
    }
    assert_eq!(offenders, Vec::<String>::new());
}

/// When main is red, its fix (a pull request labelled `blocks-ci`) must not
/// wait behind other merge-queue entries that each fail after the full CI:
/// the first job fails them within seconds (okf/ops/ci.md).
#[test]
fn the_merge_queue_lets_a_blocks_ci_fix_go_first() {
    let ci = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/ci.yml"))
        .expect("ci.yml");
    let changes = ci.split("\n    docs:").next().expect("changes job before docs");
    assert!(changes.contains("name: A pull request labelled blocks-ci goes first"));
    assert!(changes.contains("if: github.event_name == 'merge_group'"));
    assert!(changes.contains("label:blocks-ci"));
    let gate = ci.split("\n    gate:").nth(1).expect("gate job");
    assert!(
        gate.contains("needs: [changes,"),
        "the gate must see the changes job fail"
    );
}

/// cargo-mutants exits with 2 for missed and 3 for timed-out mutants; both
/// are judged by the gate. A shard that accepted only 2 failed the nightly
/// run before the gate (#234). Every `cargo mutants` call hands its exit code
/// to `cargo xtask mutants-exit`, which knows every code;
/// `--list-files` mutates nothing.
#[test]
fn every_cargo_mutants_call_ends_in_mutants_exit() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut offenders = Vec::new();
    for entry in fs::read_dir(&folder).expect("workflow folder") {
        let path = entry.expect("entry").path();
        let text = fs::read_to_string(&path).expect("workflow");
        // `--list-files` only lists and exits with 0.
        let calls = text.matches("cargo mutants ").count() - text.matches("cargo mutants --list-files").count();
        let handled = text.matches("|| cargo xtask mutants-exit $?").count();
        if calls != handled || text.contains("[ $? -eq") {
            offenders.push(format!(
                "{}: {calls} cargo mutants calls, {handled} end in mutants-exit",
                path.display()
            ));
        }
    }
    assert_eq!(offenders, Vec::<String>::new());
}
