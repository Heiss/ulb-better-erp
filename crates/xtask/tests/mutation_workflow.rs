//! Rules for the sharded mutation run (`mutation.yml`, #304). A file of its
//! own, so pull requests that add workflow rules to `workflows.rs` do not
//! collide with it.

use std::fs;
use std::path::Path;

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
