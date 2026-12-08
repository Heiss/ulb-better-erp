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
