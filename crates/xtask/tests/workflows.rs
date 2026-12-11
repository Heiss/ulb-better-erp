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

/// The jobs of a workflow, as (key, text) of each block under `jobs:`.
fn jobs(text: &str) -> Vec<(String, String)> {
    let mut jobs: Vec<(String, String)> = Vec::new();
    let Some((_, body)) = text.split_once("\njobs:\n") else {
        return jobs;
    };
    for line in body.lines() {
        let key = line.strip_prefix("    ").and_then(|rest| rest.strip_suffix(':'));
        match key {
            Some(key) if !key.starts_with(' ') && !key.contains(' ') => jobs.push((key.to_owned(), String::new())),
            _ => {
                if let Some((_, job)) = jobs.last_mut() {
                    job.push_str(line);
                    job.push('\n');
                }
            }
        }
    }
    jobs
}

/// The number after `flag` (as in `timeout-minutes: 180` or
/// `--shard-timeout-minutes 180`), every occurrence.
fn numbers_after(text: &str, flag: &str) -> Vec<u32> {
    text.match_indices(flag)
        .filter_map(|(at, _)| {
            let rest = text[at + flag.len()..].trim_start_matches([' ', ':']);
            let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
            digits.parse().ok()
        })
        .collect()
}

/// A sharded mutation run is only as fast as its slowest shard. cargo-mutants
/// slices by default, so the mutants of the slow app crate filled the first
/// shards; one ran into its 120-minute timeout and the night failed before
/// the gate (#304). Every sharded call distributes round-robin.
#[test]
fn every_sharded_cargo_mutants_call_distributes_round_robin() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut offenders = Vec::new();
    for entry in fs::read_dir(&folder).expect("workflow folder") {
        let path = entry.expect("entry").path();
        let text = fs::read_to_string(&path).expect("workflow");
        let sharded = text.matches("--shard \"").count() + text.matches("--shard $").count();
        let round_robin = text.matches("--sharding round-robin").count();
        if sharded != round_robin {
            offenders.push(format!(
                "{}: {sharded} sharded cargo mutants calls, {round_robin} with --sharding round-robin",
                path.display()
            ));
        }
    }
    assert_eq!(offenders, Vec::<String>::new());
}

/// The gate fails a shard that used more than three quarters of its job's
/// timeout, while the run is still green (#304). That only works when the
/// gate knows the real timeout: every `cargo xtask mutation-gate` call passes
/// `--shard-timeout-minutes`, equal to the `timeout-minutes` of every job of
/// the same workflow that mutates.
#[test]
fn the_mutation_gate_knows_the_timeout_of_every_mutating_job() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/workflows");
    let mut offenders = Vec::new();
    let mut gated = 0;
    for entry in fs::read_dir(&folder).expect("workflow folder") {
        let path = entry.expect("entry").path();
        let text = fs::read_to_string(&path).expect("workflow");
        let calls = text.matches("cargo xtask mutation-gate ").count();
        if calls == 0 {
            continue;
        }
        gated += 1;
        let passed = numbers_after(&text, "--shard-timeout-minutes");
        if passed.len() != calls {
            offenders.push(format!(
                "{}: {calls} mutation-gate calls, {} pass --shard-timeout-minutes",
                path.display(),
                passed.len()
            ));
        }
        for (key, job) in jobs(&text) {
            let mutates = job.matches("cargo mutants ").count() > job.matches("cargo mutants --list-files").count();
            if !mutates {
                continue;
            }
            let timeout = numbers_after(&job, "timeout-minutes:");
            if timeout.len() != 1 || passed.iter().any(|minutes| *minutes != timeout[0]) {
                offenders.push(format!(
                    "{}: job {key} has timeout-minutes {timeout:?}, the gate is passed {passed:?}",
                    path.display()
                ));
            }
        }
    }
    assert!(gated > 0, "no workflow calls cargo xtask mutation-gate");
    assert_eq!(offenders, Vec::<String>::new());
}

#[test]
fn jobs_splits_the_blocks_under_jobs() {
    let text =
        "on: push\njobs:\n    one:\n        timeout-minutes: 5\n    two-b:\n        steps:\n            - run: x\n";
    let found = jobs(text);
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].0, "one");
    assert_eq!(numbers_after(&found[0].1, "timeout-minutes:"), vec![5]);
    assert_eq!(found[1].0, "two-b");
    assert_eq!(jobs("on: push\n"), Vec::<(String, String)>::new());
}
