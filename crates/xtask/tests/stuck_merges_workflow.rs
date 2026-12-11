//! The scheduled run for stuck merges (okf/ops/stuck-merges.md).

use std::fs;
use std::path::Path;

/// PR 266 waited nine hours with auto-merge on and a green gate, outside the
/// merge queue, and nothing showed it. A scheduled run looks for such pull
/// requests and keeps one issue.
#[test]
fn a_scheduled_run_finds_pull_requests_left_out_of_the_merge_queue() {
    let text =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows/stuck-merges.yml"))
            .expect("stuck-merges.yml");
    for needed in [
        "schedule:",
        "isInMergeQueue",
        "autoMergeRequest",
        "cargo xtask stuck-merges pulls.json",
        "gh issue create",
        "gh issue close",
    ] {
        assert!(text.contains(needed), "stuck-merges.yml lacks {needed}");
    }
}
