use super::*;
use serde_json::json;
use std::collections::BTreeMap;

struct Fake(BTreeMap<String, Value>, BTreeMap<String, String>);

impl Rest for Fake {
    fn get(&self, path: &str) -> Result<Value, String> {
        self.0.get(path).cloned().ok_or_else(|| format!("unknown {path}"))
    }

    fn text(&self, path: &str) -> Result<String, String> {
        self.1.get(path).cloned().ok_or_else(|| format!("unknown {path}"))
    }
}

fn commits(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn failed_files_reads_the_gate_lines() {
    let log = "2026-12-09T02:40:00.1Z crates/core/src/bundle.rs: 70.0 % (7 of 10) is below the floor 80.0 %\n\
               2026-12-09T02:40:00.2Z total: 70.0 % (7 of 10) is below the break threshold 80.0 %\n\
               ::error::src/app.rs: 0.0 % (0 of 2) is below the floor 50.0 %\n\
               crates/core/src/bundle.rs: 70.0 % (7 of 10) is below the floor 80.0 %\n\
               notes.md: 1 % is below the floor 2 %\n\
               something else";
    assert_eq!(failed_files(log), commits(&["crates/core/src/bundle.rs", "src/app.rs"]));
    assert_eq!(failed_files(""), Vec::<String>::new());
}

#[test]
fn bisect_finds_the_first_bad_commit_and_tests_each_once() {
    let list = commits(&["a", "b", "c", "d", "e"]);
    let (culprit, steps) = bisect(&list, |commit| commit >= "c");
    assert_eq!(culprit.as_deref(), Some("c"));
    let tested: Vec<&str> = steps.iter().map(|step| step.commit.as_str()).collect();
    assert_eq!(tested, vec!["e", "c", "b"]);
    assert_eq!(
        steps.iter().map(|step| step.failing).collect::<Vec<_>>(),
        vec![true, true, false]
    );
    let (first, _) = bisect(&list, |_| true);
    assert_eq!(first.as_deref(), Some("a"));
    let (newest, newest_steps) = bisect(&list, |commit| commit == "e");
    assert_eq!(newest.as_deref(), Some("e"));
    assert_eq!(newest_steps.len(), 3);
}

#[test]
fn bisect_without_a_bad_last_commit_or_commits_finds_none() {
    let (none, steps) = bisect(&commits(&["a", "b"]), |_| false);
    assert_eq!((none, steps.len()), (None, 1));
    let (empty, no_steps) = bisect(&[], |_| true);
    assert_eq!((empty, no_steps), (None, Vec::new()));
}

fn fake() -> Fake {
    let r = "repos/o/r";
    let gets = BTreeMap::from([
        (
            format!("{r}/actions/runs/7"),
            json!({"head_sha": "bad", "created_at": "2026-12-09T02:23:00Z", "html_url": "https://x/runs/7"}),
        ),
        (
            format!("{r}/actions/workflows/mutation.yml/runs?event=schedule&branch=main&status=success&per_page=30"),
            json!({"workflow_runs": [
                {"head_sha": "later", "created_at": "2026-12-10T02:23:00Z"},
                {"head_sha": "good", "created_at": "2026-12-08T02:23:00Z"},
                {"head_sha": "older", "created_at": "2026-12-07T02:23:00Z"}
            ]}),
        ),
        (
            format!("{r}/compare/good...bad"),
            json!({"commits": [{"sha": "c1"}, {"sha": "c2"}, {"sha": "bad"}]}),
        ),
        (
            format!("{r}/actions/runs/7/jobs?per_page=100"),
            json!({"jobs": [
                {"id": 1, "conclusion": "success"},
                {"id": 2, "conclusion": "failure"},
                {"id": 3, "conclusion": "failure"}
            ]}),
        ),
        (
            format!("{r}/commits/c2/pulls"),
            json!([{"number": 12, "title": "Add it", "html_url": "https://x/pull/12"}]),
        ),
        (format!("{r}/commits/c1/pulls"), json!([])),
    ]);
    let texts = BTreeMap::from([
        (
            format!("{r}/actions/jobs/2/logs"),
            "b.rs: 1.0 % (1 of 100) is below the floor 80.0 %\n".to_owned(),
        ),
        (
            format!("{r}/actions/jobs/3/logs"),
            "a.rs: 1.0 % (1 of 100) is below the floor 80.0 %\nb.rs: 1.0 % (1 of 100) is below the floor 80.0 %\n"
                .to_owned(),
        ),
    ]);
    Fake(gets, texts)
}

#[test]
fn plan_reads_the_last_green_night_the_commits_and_the_files() {
    let found = plan(&fake(), "o/r", "7").unwrap();
    assert_eq!(
        found,
        Plan {
            good: "good".to_owned(),
            failing: "bad".to_owned(),
            commits: commits(&["c1", "c2", "bad"]),
            files: commits(&["a.rs", "b.rs"]),
            run: "https://x/runs/7".to_owned(),
        }
    );
}

#[test]
fn plan_fails_without_a_green_night_or_a_run() {
    assert!(plan(&fake(), "o/r", "8").is_err());
    let mut lonely = fake();
    lonely.0.insert(
        "repos/o/r/actions/workflows/mutation.yml/runs?event=schedule&branch=main&status=success&per_page=30"
            .to_owned(),
        json!({"workflow_runs": [
            {"head_sha": "later", "created_at": "2026-12-10T02:23:00Z"},
            {"head_sha": "same", "created_at": "2026-12-09T02:23:00Z"}
        ]}),
    );
    assert_eq!(
        plan(&lonely, "o/r", "7"),
        Err("no green nightly run before the red one".to_owned())
    );
    let mut broken = fake();
    broken.0.insert("repos/o/r/actions/runs/7".to_owned(), json!({}));
    assert_eq!(
        plan(&broken, "o/r", "7"),
        Err("repos/o/r/actions/runs/7: no `head_sha`".to_owned())
    );
}

#[test]
fn pull_of_names_the_first_pull_request() {
    let rest = fake();
    assert_eq!(
        pull_of(&rest, "o/r", "c2"),
        Some(PullRef {
            number: 12,
            title: "Add it".to_owned(),
            address: "https://x/pull/12".to_owned()
        })
    );
    assert_eq!(pull_of(&rest, "o/r", "c1"), None);
    assert_eq!(pull_of(&rest, "o/r", "unknown"), None);
}

fn outcome(culprit: Option<&str>, steps: Vec<Step>, pull: Option<PullRef>, files: &[&str]) -> Outcome {
    Outcome {
        plan: Plan {
            good: "0123456789abcdef".to_owned(),
            failing: "fedcba9876543210".to_owned(),
            commits: commits(&["c1", "c2"]),
            files: commits(files),
            run: "https://x/runs/7".to_owned(),
        },
        culprit: culprit.map(str::to_owned),
        steps,
        pull,
    }
}

#[test]
fn issue_names_the_pull_request_and_the_steps() {
    let steps = vec![
        Step {
            commit: "c2".to_owned(),
            failing: true,
        },
        Step {
            commit: "c1".to_owned(),
            failing: false,
        },
    ];
    let pull = PullRef {
        number: 12,
        title: "Add it".to_owned(),
        address: "https://x/pull/12".to_owned(),
    };
    let (title, body) = issue_text(&outcome(Some("c2"), steps, Some(pull), &["a.rs"]));
    assert_eq!(title, "Night run red: #12 Add it");
    assert_eq!(
        body,
        "<!-- night-culprit -->\n\
         The nightly mutation run https://x/runs/7 on main is red. Last green nightly run: 0123456789; red: fedcba9876; 2 commit(s) in between.\n\n\
         Files below their floor, mutated at each step:\n* a.rs\n\n\
         First failing commit: c2, pull request #12 \u{201e}Add it\u{201c} (https://x/pull/12).\n\n\
         Steps (oldest side good):\n* c2: fails\n* c1: passes\n\n\
         A red night is fixed first (label blocks-ci). Written by `cargo xtask night-culprit`; it changes nothing in the repository."
    );
}

#[test]
fn issue_without_culprit_says_why() {
    let (title, body) = issue_text(&outcome(None, Vec::new(), None, &[]));
    assert_eq!(title, "Night run red on fedcba9876");
    assert!(body.contains("No file below its floor could be read from the log; the search did not run."));
    assert!(body.contains("\nNo culprit found.\n"));
    let passed = vec![Step {
        commit: "c2".to_owned(),
        failing: false,
    }];
    let (_, flaky) = issue_text(&outcome(None, passed, None, &["a.rs"]));
    assert!(
        flaky.contains("The last commit fedcba9876 met the floors when run again: a night-only cause. No culprit.")
    );
    let (_, orphan) = issue_text(&outcome(Some("c2"), Vec::new(), None, &["a.rs"]));
    assert!(orphan.contains("First failing commit: c2 (no pull request found for it)."));
}

#[test]
fn run_refuses_an_unknown_command() {
    assert!(run(&[]).is_err());
    assert!(run(&["guess".to_owned()]).is_err());
}
