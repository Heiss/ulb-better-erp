//! `cargo xtask runner-lost`: whether a failed mutation run lost only
//! runners, so that `mutation-rerun.yml` re-runs its failed jobs once.
//!
//! Found 2026-12-11 (#304 follow-up): after the shards were balanced, a run
//! still failed before the gate because one of 24 shards lost its hosted
//! runner ("The hosted runner lost communication with the server", an
//! annotation of the job). Such a loss says nothing about the code but costs
//! a whole night. A failure of any other kind, also a bare "The operation was
//! canceled", is never re-run.

use serde_json::Value;

/// Annotation texts of GitHub when a hosted runner is gone.
pub const LOST: [&str; 2] = [
    "The hosted runner lost communication with the server",
    "The runner has received a shutdown signal",
];

/// Judges the jobs of one run: a JSON array of `{name, conclusion,
/// messages}`, where `messages` are the annotation texts of the job.
///
/// # Errors
///
/// One line per failed job whose annotations name no runner loss, or one
/// line when no job failed or the input is not such an array. `Ok` means
/// every failed job lost its runner: re-run the failed jobs.
pub fn check(jobs: &Value) -> Result<(), Vec<String>> {
    let jobs = jobs
        .as_array()
        .ok_or_else(|| vec!["expected a JSON array of jobs".to_owned()])?;
    let failed: Vec<&Value> = jobs
        .iter()
        .filter(|job| matches!(job["conclusion"].as_str(), Some("failure" | "cancelled" | "timed_out")))
        .collect();
    if failed.is_empty() {
        return Err(vec!["no job failed".to_owned()]);
    }
    let problems: Vec<String> = failed
        .iter()
        .filter(|job| !lost(job))
        .map(|job| {
            format!(
                "{}: {} without a lost runner, not re-run",
                job["name"].as_str().unwrap_or("?"),
                job["conclusion"].as_str().unwrap_or("?")
            )
        })
        .collect();
    if problems.is_empty() { Ok(()) } else { Err(problems) }
}

fn lost(job: &Value) -> bool {
    job["messages"].as_array().is_some_and(|messages| {
        messages
            .iter()
            .filter_map(Value::as_str)
            .any(|text| LOST.iter().any(|lost| text.contains(lost)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn job(name: &str, conclusion: &str, messages: &[&str]) -> Value {
        json!({"name": name, "conclusion": conclusion, "messages": messages})
    }

    #[test]
    fn only_lost_runners_are_re_run() {
        let jobs = json!([
            job("shard 1", "success", &[]),
            job(
                "shard 12",
                "failure",
                &["The hosted runner lost communication with the server. Anything ..."]
            ),
            job(
                "shard 3",
                "failure",
                &["The runner has received a shutdown signal. This can happen ..."]
            ),
            job("gate", "skipped", &[]),
        ]);
        assert_eq!(check(&jobs), Ok(()));
    }

    #[test]
    fn any_other_failure_is_not_re_run() {
        let jobs = json!([
            job(
                "shard 12",
                "failure",
                &["The hosted runner lost communication with the server."]
            ),
            job("shard 4", "failure", &["Process completed with exit code 1."]),
            job("shard 5", "cancelled", &[]),
            job(
                "shard 6",
                "timed_out",
                &["The job has exceeded the maximum execution time"]
            ),
        ]);
        assert_eq!(
            check(&jobs),
            Err(vec![
                "shard 4: failure without a lost runner, not re-run".to_owned(),
                "shard 5: cancelled without a lost runner, not re-run".to_owned(),
                "shard 6: timed_out without a lost runner, not re-run".to_owned(),
            ])
        );
        assert_eq!(
            check(&json!([{"conclusion": "failure"}])),
            Err(vec!["?: failure without a lost runner, not re-run".to_owned()])
        );
    }

    #[test]
    fn a_green_run_or_bad_input_is_not_re_run() {
        assert_eq!(
            check(&json!([job("a", "success", &[])])),
            Err(vec!["no job failed".to_owned()])
        );
        assert_eq!(check(&json!({})), Err(vec!["expected a JSON array of jobs".to_owned()]));
    }
}
