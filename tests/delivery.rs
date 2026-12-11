//! Bundle gitlab-sync, slice #20 (ANF-02, WI-10): merge requests, pipelines
//! and environments of a work item, on REST and MCP alike, kept fresh by
//! GitLab's webhooks and a polling fallback. GitLab is a fake of the test's
//! own (`tests/fake_gitlab`) serving `recorded/delivery.json`.

use app::bundles::gitlab_sync::delivery::{ITEMS_PER_RUN, RefreshOldest};
use app::bundles::gitlab_sync::models::{
    GitLabEnvironment, GitLabGroupLink, GitLabMergeRequest, GitLabRefresh, WorkItem,
};
use app::http::webhooks;
use app::models::User;
use app::org::{OrgUnit, OrgUnitKind, OrgUnitMember};
use app::registry::Command;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

mod admission;
mod doors;
mod fake_gitlab;

fn with_gitlab() -> Application {
    fake_gitlab::fresh(&["healthy", "delivery"])
}

fn command(name: &str) -> &'static Command {
    app::registry::command(name).unwrap_or_else(|| panic!("{name} is registered"))
}

async fn delivery(app: &Application, user: &User, item: u64) -> (u16, Value) {
    let input = json!({ "item_id": item });
    let command = command("gitlab_sync.items.delivery");
    let rest = doors::rest(app, user, command, &input).await;
    let mcp = doors::tool(app, user, command, &input).await;
    assert_eq!(rest.0, mcp.0, "REST {} MCP {}", rest.1, mcp.1);
    if rest.0 < 300 {
        assert_eq!(rest.1, mcp.1);
    }
    rest
}

/// The team Web of the department, linked to group 11, and a work item of
/// it: issue `iid` of project 101.
async fn web_item(iid: u64) -> WorkItem {
    let root = admission::root().await;
    let web = match OrgUnit::query()
        .filter(OrgUnit::name.eq("Web"))
        .first()
        .await
        .expect("query")
    {
        Some(web) => web,
        None => {
            let web = create!(OrgUnit {
                parent_id: Some(root.id),
                kind_id: root.kind_id,
                name: "Web"
            })
            .await
            .expect("unit");
            create!(GitLabGroupLink {
                org_unit_id: web.id,
                group_id: 11_u64,
                group_path: "ulb/it/web",
                level: "team"
            })
            .await
            .expect("link");
            web
        }
    };
    // Several items may share an iid (the fallback test); the issue id
    // stays unique.
    static NEXT_ISSUE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(60_000);
    let issue = NEXT_ISSUE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    create!(WorkItem {
        org_unit_id: web.id,
        gitlab_project_id: 101_u64,
        gitlab_issue_id: Some(issue),
        gitlab_iid: Some(iid),
        title: "Katalogexport",
        state: "opened",
        web_url: Some(format!("https://git.example.test/ulb/it/web/portal/-/issues/{iid}")),
        sync_state: "synced"
    })
    .await
    .expect("item")
}

/// A member of an isolated institute beside the department.
async fn outsider() -> User {
    let root = admission::root().await;
    let kind = create!(OrgUnitKind {
        key: "institute",
        label: "Institut",
        isolated: true,
        owns_services: false
    })
    .await
    .expect("kind");
    let institute = create!(OrgUnit {
        parent_id: Some(root.id),
        kind_id: kind.id,
        name: "Institut"
    })
    .await
    .expect("institute");
    let user = User::factory().create().await.expect("account");
    create!(OrgUnitMember {
        org_unit_id: institute.id,
        user_id: user.id
    })
    .await
    .expect("member");
    user
}

fn merge_request_hook(description: &str) -> Value {
    json!({
        "object_kind": "merge_request",
        "project": { "id": 101 },
        "object_attributes": { "iid": 3, "title": "Katalogexport", "description": description },
    })
}

async fn post_hook(app: &Application, token: &str, event: &str, body: &Value) -> u16 {
    app.post("/webhooks/gitlab")
        .header("x-gitlab-token", token)
        .header("x-gitlab-event", event)
        .json(body.clone())
        .await
        .status()
        .as_u16()
}

async fn merge_requests_of(item: u64) -> usize {
    GitLabMergeRequest::query()
        .filter(GitLabMergeRequest::work_item_id.eq(item))
        .get()
        .await
        .expect("rows")
        .len()
}

#[laravel::test(app = with_gitlab)]
async fn a_work_item_shows_its_merge_requests_pipelines_and_environments(app: Application) {
    let item = web_item(7).await;
    let reader = admission::member().await;
    let (status, empty) = delivery(&app, &reader, item.id).await;
    assert_eq!(status, 200);
    assert_eq!(
        empty,
        json!({ "id": format!("WI-{}", item.id), "merge_requests": [], "environments": [], "refreshed_at": null })
    );

    app.job(RefreshOldest).await.assert_succeeded();
    let (_, view) = delivery(&app, &reader, item.id).await;
    assert_eq!(
        view["merge_requests"],
        json!([
            {
                "project_id": 101, "iid": 3, "title": "Katalogexport: Stapelverarbeitung", "state": "opened",
                "source_branch": "feature/Export-Batch",
                "web_url": "https://git.example.test/ulb/it/web/portal/-/merge_requests/3",
                "pipeline": { "status": "running", "web_url": "https://git.example.test/ulb/it/web/portal/-/pipelines/8801" },
                "review_app": "review/feature-export-batch",
            },
            {
                "project_id": 102, "iid": 2, "title": "CLI: Export-Befehl", "state": "merged",
                "source_branch": "fix/export-command",
                "web_url": "https://git.example.test/ulb/it/web/tools/cli/-/merge_requests/2",
                "pipeline": null, "review_app": null,
            },
        ])
    );
    let environments: Vec<(&str, &str, &Value)> = view["environments"]
        .as_array()
        .expect("environments")
        .iter()
        .map(|environment| {
            (
                environment["name"].as_str().unwrap_or_default(),
                environment["state"].as_str().unwrap_or_default(),
                &environment["review_app_of"],
            )
        })
        .collect();
    assert_eq!(
        environments,
        vec![
            ("production", "available", &Value::Null),
            ("review/feature-export-batch", "available", &json!(3)),
            ("review/old-branch", "stopped", &Value::Null),
            ("staging", "available", &Value::Null),
        ],
        "every environment of the project, review apps included"
    );
    assert!(view["refreshed_at"].is_string(), "{view}");
    assert_eq!(delivery(&app, &outsider().await, item.id).await.0, 404);
    assert_eq!(delivery(&app, &reader, item.id + 1000).await.0, 404);
}

#[laravel::test(app = with_gitlab)]
async fn a_merge_request_webhook_refreshes_the_work_items_it_names(app: Application) {
    let gitlab = fake_gitlab::current();
    let named = web_item(7).await;
    let other = web_item(8).await;
    let token = gitlab.webhook_token.clone();

    assert_eq!(
        post_hook(&app, &token, "Merge Request Hook", &merge_request_hook("Closes #7")).await,
        204
    );
    assert_eq!(merge_requests_of(named.id).await, 2, "refreshed at once");
    assert_eq!(merge_requests_of(other.id).await, 0);
    let refreshed = GitLabRefresh::query().get().await.expect("refreshes");
    assert_eq!(
        refreshed.iter().map(|row| row.subject.as_str()).collect::<Vec<_>>(),
        vec![format!("item:{}", named.id).as_str()],
        "only the named work item, no environments for a merge request event"
    );

    let before = gitlab.seen().len();
    assert_eq!(
        post_hook(
            &app,
            &token,
            "Pipeline Hook",
            &json!({ "project": { "id": 101 }, "merge_request": { "iid": 3 } })
        )
        .await,
        204
    );
    assert_eq!(GitLabEnvironment::query().get().await.expect("environments").len(), 4);
    let asked: Vec<String> = gitlab.seen()[before..].iter().map(|seen| seen.key.clone()).collect();
    assert!(
        asked.iter().any(|key| key.contains("/issues/7/related_merge_requests")),
        "the linked work item is read again: {asked:?}"
    );
    assert!(!asked.iter().any(|key| key.contains("/issues/8/")), "{asked:?}");

    let before = gitlab.seen().len();
    assert_eq!(
        post_hook(&app, &token, "Deployment Hook", &json!({ "project": { "id": 101 } })).await,
        204
    );
    assert_eq!(
        gitlab.seen()[before..]
            .iter()
            .map(|seen| seen.key.as_str())
            .collect::<Vec<_>>(),
        vec!["GET /api/v4/projects/101/environments?per_page=100&page=1"]
    );
    let before = gitlab.seen().len();
    assert_eq!(
        post_hook(&app, &token, "Push Hook", &json!({ "project": { "id": 101 } })).await,
        204
    );
    assert_eq!(
        gitlab.seen().len(),
        before,
        "an event the platform does not read asks nothing"
    );
}

#[laravel::test(app = with_gitlab)]
async fn the_webhook_exists_only_for_gitlab_with_its_token(app: Application) {
    let gitlab = fake_gitlab::current();
    let item = web_item(7).await;
    let hook = merge_request_hook("Closes #7");
    for wrong in ["", "wrong", &format!("{}x", gitlab.webhook_token)] {
        assert_eq!(
            post_hook(&app, wrong, "Merge Request Hook", &hook).await,
            404,
            "{wrong}"
        );
    }
    let response = app
        .post("/webhooks/gitlab")
        .header("x-gitlab-event", "Merge Request Hook")
        .json(hook.clone())
        .await;
    assert_eq!(response.status(), 404);
    assert_eq!(response.header("set-cookie"), None, "no session for a machine");
    let broken = app
        .post("/webhooks/gitlab")
        .header("x-gitlab-token", gitlab.webhook_token.as_str())
        .header("content-type", "application/json")
        .body("{")
        .await;
    assert_eq!(broken.status(), 400);
    assert_eq!(app.post("/webhooks/other").json(hook.clone()).await.status(), 404);
    assert_eq!(merge_requests_of(item.id).await, 0);

    app::registry::set_switch("gitlab-sync", 0, false)
        .await
        .expect("switch");
    assert_eq!(
        post_hook(&app, &gitlab.webhook_token, "Merge Request Hook", &hook).await,
        404
    );
    assert_eq!(merge_requests_of(item.id).await, 0, "switched off");
}

#[laravel::test]
async fn without_a_webhook_token_there_is_no_webhook(app: Application) {
    let hook = merge_request_hook("Closes #7");
    assert_eq!(post_hook(&app, "anything", "Merge Request Hook", &hook).await, 404);
    app.job(RefreshOldest).await.assert_succeeded();
}

/// The fallback takes the items tried longest ago. Every try counts, read
/// or refused, so items GitLab keeps refusing cannot take every run's
/// places and starve the others (finding of the review of #20).
#[laravel::test(app = with_gitlab)]
async fn the_fallback_reads_the_work_items_read_longest_ago(app: Application) {
    let mut gone = Vec::new();
    for _ in 0..=ITEMS_PER_RUN {
        gone.push(web_item(404).await);
    }
    let mut items = Vec::new();
    for _ in 0..ITEMS_PER_RUN {
        items.push(web_item(8).await);
    }
    let rows = || async {
        GitLabRefresh::query()
            .get()
            .await
            .expect("refreshes")
            .into_iter()
            .map(|row| (row.subject, row.refreshed_at.is_some()))
            .collect::<Vec<_>>()
    };
    app.job(RefreshOldest).await.assert_succeeded();
    let first = rows().await;
    assert_eq!(
        first.iter().filter(|(subject, _)| subject.starts_with("item:")).count(),
        ITEMS_PER_RUN,
        "{first:?}"
    );
    assert!(first.contains(&("project:101".to_owned(), true)));
    app.job(RefreshOldest).await.assert_succeeded();
    app.job(RefreshOldest).await.assert_succeeded();
    let third = rows().await;
    for item in &items {
        assert!(
            third.contains(&(format!("item:{}", item.id), true)),
            "every readable item within three runs: {third:?}"
        );
    }
    for item in &gone {
        assert!(
            third.contains(&(format!("item:{}", item.id), false)),
            "a refused read is tried, never counted as read: {third:?}"
        );
    }
}

/// Every webhook path is a lower-case name under `/webhooks/`, used once;
/// GitLab's is among them.
#[test]
fn every_webhook_has_its_own_path_under_webhooks() {
    assert_eq!(webhooks::problems(), Vec::<String>::new());
    assert!(webhooks::webhooks().iter().any(|hook| hook.path == "/webhooks/gitlab"));
}

/// Anyone can post to a webhook: a large body is refused unread and an
/// address gets a bounded number of calls a minute.
#[laravel::test(app = with_gitlab)]
async fn webhooks_are_capped_in_size_and_number(app: Application) {
    let big = "x".repeat(webhooks::MAX_BODY + 1);
    let response = app
        .post("/webhooks/gitlab")
        .header("content-type", "application/json")
        .body(big)
        .await;
    assert_eq!(response.status(), 413);
    // The bucket refills while the test runs (PER_MINUTE / 60 a second),
    // so the 429 comes a few calls after PER_MINUTE, never before.
    let hook = merge_request_hook("Closes #7");
    let mut calls = 1;
    loop {
        let status = post_hook(&app, "wrong", "Merge Request Hook", &hook).await;
        calls += 1;
        if status == 429 {
            break;
        }
        assert_eq!(status, 404);
        assert!(calls < 2 * webhooks::PER_MINUTE, "never limited");
    }
    assert!(calls > webhooks::PER_MINUTE, "limited after {calls} calls");
}
