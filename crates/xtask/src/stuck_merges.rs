//! Pull requests that wait for a merge that never comes (`cargo xtask
//! stuck-merges`, okf/ops/stuck-merges.md).
//!
//! PR 266 had auto-merge on, a green CI Gate and no conflict from
//! 2026-12-10 14:51 UTC, yet GitHub never put it into the merge queue; six
//! later pull requests passed it. Nothing showed it: the pull request looked
//! done. The scheduled workflow `stuck-merges.yml` reads every open pull
//! request through GraphQL and this module names each one that is ready
//! (auto-merge on, mergeable, CI Gate green) but not in the queue, once both
//! the auto-merge request and the gate are older than a grace time.

use std::fmt::Write as _;

use serde::Deserialize;

/// The check that the ruleset of main requires.
pub const GATE: &str = "CI Gate";

#[derive(Debug, Deserialize)]
struct Response {
    data: Data,
}

#[derive(Debug, Deserialize)]
struct Data {
    repository: Repository,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Repository {
    pull_requests: Nodes<PullRequest>,
}

#[derive(Debug, Deserialize)]
struct Nodes<T> {
    nodes: Vec<T>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PullRequest {
    number: u64,
    title: String,
    is_draft: bool,
    is_in_merge_queue: bool,
    merge_state_status: String,
    auto_merge_request: Option<AutoMerge>,
    commits: Nodes<CommitNode>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct AutoMerge {
    enabled_at: String,
}

#[derive(Debug, Deserialize)]
struct CommitNode {
    commit: Commit,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Commit {
    check_suites: Nodes<CheckSuite>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CheckSuite {
    check_runs: Nodes<CheckRun>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CheckRun {
    name: String,
    conclusion: Option<String>,
    completed_at: Option<String>,
}

/// A pull request that is ready but not in the merge queue.
#[derive(Debug, PartialEq, Eq)]
pub struct Stuck {
    pub number: u64,
    pub title: String,
    /// The later of the auto-merge request and the green gate.
    pub ready_since: String,
}

/// The newest completed CI Gate run of the head commit, if it succeeded:
/// its completion time.
fn green_gate(pull: &PullRequest) -> Option<String> {
    let mut runs: Vec<&CheckRun> = pull
        .commits
        .nodes
        .iter()
        .flat_map(|node| &node.commit.check_suites.nodes)
        .flat_map(|suite| &suite.check_runs.nodes)
        .filter(|run| run.name == GATE && run.completed_at.is_some())
        .collect();
    runs.sort_by(|a, b| a.completed_at.cmp(&b.completed_at));
    let last = runs.last()?;
    (last.conclusion.as_deref() == Some("SUCCESS"))
        .then(|| last.completed_at.clone())
        .flatten()
}

/// Every pull request of the GraphQL answer `json` that has been ready since
/// before `before` (UTC, `YYYY-MM-DDTHH:MM:SSZ`, compared as text) and is
/// not in the merge queue.
pub fn find(json: &str, before: &str) -> Result<Vec<Stuck>, String> {
    let response: Response = serde_json::from_str(json).map_err(|error| format!("GraphQL answer: {error}"))?;
    let mut stuck: Vec<Stuck> = response
        .data
        .repository
        .pull_requests
        .nodes
        .into_iter()
        .filter(|pull| !pull.is_draft && !pull.is_in_merge_queue && pull.merge_state_status == "CLEAN")
        .filter_map(|pull| {
            let enabled = pull.auto_merge_request.as_ref()?.enabled_at.clone();
            let gate = green_gate(&pull)?;
            let ready_since = enabled.max(gate);
            (ready_since.as_str() < before).then_some(Stuck {
                number: pull.number,
                title: pull.title,
                ready_since,
            })
        })
        .collect();
    stuck.sort_by_key(|pull| pull.number);
    Ok(stuck)
}

/// The issue body for `stuck`, `None` when nothing is stuck.
pub fn report(stuck: &[Stuck]) -> Option<String> {
    if stuck.is_empty() {
        return None;
    }
    let mut text = String::from(
        "These pull requests have auto-merge on, no conflict and a green CI Gate, but GitHub did not put them into the merge queue:\n\n",
    );
    for pull in stuck {
        let _ = writeln!(
            text,
            "- #{} {} (ready since {})",
            pull.number, pull.title, pull.ready_since
        );
    }
    text.push_str(
        "\nFix: update the branch (`gh api -X PUT repos/{owner}/{repo}/pulls/<n>/update-branch`) and enable auto-merge again; \
         the update turns auto-merge off. okf/ops/stuck-merges.md. This issue is updated by the scheduled workflow \
         `stuck-merges.yml` and closed by it once nothing is stuck.\n",
    );
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pull(number: u64, queued: bool, state: &str, auto: Option<&str>, gates: &[(&str, &str)]) -> String {
        let auto = auto.map_or("null".to_owned(), |at| format!(r#"{{"enabledAt":"{at}"}}"#));
        let runs: Vec<String> = gates
            .iter()
            .map(|(conclusion, at)| format!(r#"{{"name":"{GATE}","conclusion":"{conclusion}","completedAt":"{at}"}}"#))
            .collect();
        format!(
            r#"{{"number":{number},"title":"PR {number}","isDraft":false,"isInMergeQueue":{queued},
            "mergeStateStatus":"{state}","autoMergeRequest":{auto},
            "commits":{{"nodes":[{{"commit":{{"checkSuites":{{"nodes":[
              {{"checkRuns":{{"nodes":[{{"name":"Rust lint and tests","conclusion":"SUCCESS","completedAt":"2026-12-10T14:30:00Z"}}]}}}},
              {{"checkRuns":{{"nodes":[{}]}}}}]}}}}}}]}}}}"#,
            runs.join(",")
        )
    }

    fn answer(pulls: &[String]) -> String {
        format!(
            r#"{{"data":{{"repository":{{"pullRequests":{{"nodes":[{}]}}}}}}}}"#,
            pulls.join(",")
        )
    }

    const BEFORE: &str = "2026-12-10T15:30:00Z";

    /// The case of PR 266: ready since 14:51, not in the queue.
    #[test]
    fn a_ready_pull_request_outside_the_queue_is_stuck() {
        let json = answer(&[pull(
            266,
            false,
            "CLEAN",
            Some("2026-12-10T14:39:42Z"),
            &[("SUCCESS", "2026-12-10T14:51:15Z")],
        )]);
        let stuck = find(&json, BEFORE).unwrap();
        assert_eq!(
            stuck,
            vec![Stuck {
                number: 266,
                title: "PR 266".to_owned(),
                ready_since: "2026-12-10T14:51:15Z".to_owned()
            }]
        );
        let body = report(&stuck).unwrap();
        assert!(body.contains("- #266 PR 266 (ready since 2026-12-10T14:51:15Z)"));
        assert!(body.contains("update-branch"));
    }

    #[test]
    fn auto_merge_enabled_after_the_gate_counts_from_the_request() {
        let json = answer(&[pull(
            1,
            false,
            "CLEAN",
            Some("2026-12-10T15:00:00Z"),
            &[("SUCCESS", "2026-12-10T14:00:00Z")],
        )]);
        assert_eq!(find(&json, BEFORE).unwrap()[0].ready_since, "2026-12-10T15:00:00Z");
        assert_eq!(find(&json, "2026-12-10T15:00:00Z").unwrap(), vec![]);
    }

    #[test]
    fn waiting_queued_blocked_or_manual_pull_requests_are_not_stuck() {
        let green = [("SUCCESS", "2026-12-10T14:00:00Z")];
        let at = Some("2026-12-10T14:00:00Z");
        let json = answer(&[
            // In the queue: it waits its turn.
            pull(1, true, "CLEAN", at, &green),
            // A conflict or a missing check: not GitHub's fault.
            pull(2, false, "DIRTY", at, &green),
            pull(3, false, "BLOCKED", at, &green),
            // Nobody asked for the merge.
            pull(4, false, "CLEAN", None, &green),
            // Gate red, still running, or absent.
            pull(5, false, "CLEAN", at, &[("FAILURE", "2026-12-10T14:00:00Z")]),
            pull(6, false, "CLEAN", at, &[]),
            // Green only within the grace time.
            pull(7, false, "CLEAN", at, &[("SUCCESS", "2026-12-10T15:30:01Z")]),
            // A newer run of the gate failed.
            pull(
                8,
                false,
                "CLEAN",
                at,
                &[("SUCCESS", "2026-12-10T14:00:00Z"), ("FAILURE", "2026-12-10T14:10:00Z")],
            ),
        ]);
        assert_eq!(find(&json, BEFORE).unwrap(), vec![]);
        assert_eq!(report(&[]), None);
    }

    #[test]
    fn a_draft_is_not_stuck_and_results_are_sorted() {
        let green = [("SUCCESS", "2026-12-10T14:00:00Z")];
        let at = Some("2026-12-10T14:00:00Z");
        let draft = pull(9, false, "CLEAN", at, &green).replace(r#""isDraft":false"#, r#""isDraft":true"#);
        let json = answer(&[
            pull(20, false, "CLEAN", at, &green),
            draft,
            pull(10, false, "CLEAN", at, &green),
        ]);
        let numbers: Vec<u64> = find(&json, BEFORE).unwrap().iter().map(|pull| pull.number).collect();
        assert_eq!(numbers, vec![10, 20]);
    }

    #[test]
    fn a_broken_answer_is_an_error() {
        assert!(
            find(r#"{"errors":[{"message":"x"}]}"#, BEFORE)
                .unwrap_err()
                .starts_with("GraphQL answer:")
        );
    }
}
