//! GDPR redaction in the event log (#149): the values go, the history
//! stays, the redaction is itself an event, and only the maintenance role
//! may run it. The fixture type `RX` exists only in this test binary.
//! The pure rules are tested in `crates/core/src/events_tests.rs`.

use app::events::log::scopes::{ScopeFuture, ScopeLookup, ScopedType};
use app::events::log::{self, AppendError, ArtifactEvent, RedactionRefused};
use app::references::{ArtifactType, Badge, Lookup, ResolveFuture};
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::Value;
use ulb_core::InformationClass;
use ulb_core::events::{Actor, GITLAB, NewEvent, PLATFORM, REDACTED, REDACTED_ACTION, RedactError, Redaction};
use ulb_core::registry::CORE;

inventory::submit! {
    ArtifactType { prefix: "RX", bundle: CORE, label: "Schwärzungsartefakt", class: InformationClass::V2, resolve: fixture }
}

inventory::submit! {
    ArtifactType { prefix: "RXS", bundle: CORE, label: "Schwärzungsartefakt mit Bereich", class: InformationClass::V2, resolve: fixture }
}

inventory::submit! {
    ScopedType { prefix: "RXS", visible: every_scope }
}

fn every_scope(lookup: ScopeLookup) -> ScopeFuture {
    Box::pin(async move { Ok(lookup.scopes) })
}

fn fixture(lookup: Lookup) -> ResolveFuture {
    Box::pin(async move {
        Ok(lookup
            .numbers
            .iter()
            .map(|number| {
                (
                    *number,
                    Badge {
                        title: format!("Artefakt {number}"),
                        summary: String::new(),
                        url: format!("/fixtures/{number}"),
                        class: InformationClass::V2,
                        space: None,
                    },
                )
            })
            .collect())
    })
}

const REASON: &str = "Antrag nach Art. 17, Az. 2026-17";

/// A GitLab change of a person's record: name and email change, the role stays.
async fn personal_event() -> ArtifactEvent {
    let at = laravel::now().timestamp().as_millisecond() - 60_000;
    log::append(NewEvent {
        artifact: "RX-1".parse().expect("valid ID"),
        actor: Actor::External("Jane Doe".to_owned()),
        action: "person.changed".to_owned(),
        source: GITLAB.to_owned(),
        occurred_at_ms: Some(at),
        external_id: Some("gl-1".to_owned()),
        before: Some(json!({ "name": "Jane Roe", "email": "jane@roe.test", "role": "staff" })),
        after: Some(json!({ "name": "Jane Doe", "email": "jane@doe.test", "role": "staff" })),
        scope: None,
    })
    .await
    .expect("database")
    .expect("valid event")
}

fn request(event: &ArtifactEvent, fields: &[&str]) -> Redaction {
    Redaction {
        event_id: event.id,
        fields: fields.iter().map(|field| (*field).to_owned()).collect(),
        blank_actor_name: false,
        reason: REASON.to_owned(),
        actor: Actor::Account(42),
    }
}

async fn reload(id: u64) -> ArtifactEvent {
    ArtifactEvent::find(id).await.expect("database").expect("event")
}

fn value(state: Option<&db::Json<Value>>) -> Value {
    state.map(|db::Json(value)| value.clone()).unwrap_or(Value::Null)
}

#[laravel::test]
async fn a_redaction_replaces_the_values_and_keeps_the_history(_app: Application) {
    let event = personal_event().await;
    let logged = log::redact(request(&event, &["name", "email", "missing"]))
        .await
        .expect("database")
        .expect("redacted");

    let after = reload(event.id).await;
    assert_eq!(
        value(after.before.as_ref()),
        json!({ "name": REDACTED, "email": REDACTED, "role": "staff" })
    );
    assert_eq!(
        value(after.after.as_ref()),
        json!({ "name": REDACTED, "email": REDACTED, "role": "staff" })
    );
    assert_eq!(
        after.actor_name.as_deref(),
        Some("Jane Doe"),
        "the name stays unless asked"
    );
    assert_eq!(
        (
            after.action.as_str(),
            after.source.as_str(),
            after.external_id.as_deref()
        ),
        ("person.changed", "gitlab", Some("gl-1"))
    );
    assert_eq!(
        (after.occurred_at, after.recorded_at),
        (event.occurred_at, event.recorded_at)
    );
    assert_eq!(after.fields.0, event.fields.0);

    let redaction = reload(logged).await;
    assert_eq!(redaction.action, REDACTED_ACTION);
    assert_eq!(redaction.source, PLATFORM);
    assert_eq!(redaction.actor_id, Some(42));
    assert_eq!(redaction.occurred_at, redaction.recorded_at);
    assert!(redaction.recorded_at >= event.recorded_at);
    assert_eq!(
        (redaction.artifact_prefix.as_str(), redaction.artifact_number),
        ("RX", 1)
    );
    assert_eq!(redaction.fields.0, ["email", "missing", "name"]);
    assert_eq!(value(redaction.before.as_ref()), Value::Null);
    assert_eq!(
        value(redaction.after.as_ref()),
        json!({ "event": event.id, "reason": REASON, "actor_name_blanked": false })
    );
    let stored = format!("{:?}", redaction);
    assert!(
        !stored.contains("jane@"),
        "the redaction event holds no values: {stored}"
    );
}

#[laravel::test]
async fn a_redaction_can_blank_the_external_actor_name(_app: Application) {
    let event = personal_event().await;
    let only_name = Redaction {
        fields: Vec::new(),
        blank_actor_name: true,
        actor: Actor::System,
        ..request(&event, &[])
    };
    let logged = log::redact(only_name).await.expect("database").expect("redacted");
    let after = reload(event.id).await;
    assert_eq!(after.actor_name, None);
    assert_eq!(
        value(after.after.as_ref())["name"],
        "Jane Doe",
        "only the actor's name went"
    );
    let redaction = reload(logged).await;
    assert_eq!(value(redaction.after.as_ref())["actor_name_blanked"], true);
    assert_eq!(redaction.actor_name, None);
    assert_eq!(redaction.actor_id, None, "the system redacted");
}

#[laravel::test]
async fn a_refused_redaction_changes_nothing(app: Application) {
    let event = personal_event().await;
    let short = Redaction {
        reason: "kurz".to_owned(),
        ..request(&event, &["name"])
    };
    assert_eq!(
        log::redact(short).await.expect("database").err(),
        Some(RedactionRefused::Rule(RedactError::Reason))
    );
    let unknown = Redaction {
        event_id: event.id + 1000,
        ..request(&event, &["name"])
    };
    assert_eq!(
        log::redact(unknown).await.expect("database").err(),
        Some(RedactionRefused::NotFound(event.id + 1000))
    );
    assert_eq!(
        log::redact(request(&event, &["nowhere"]))
            .await
            .expect("database")
            .err(),
        Some(RedactionRefused::NothingThere(event.id))
    );
    app.assert_database_count("artifact_events", 1).await;
    assert_eq!(value(reload(event.id).await.after.as_ref())["name"], "Jane Doe");
}

#[laravel::test]
async fn the_flag_alone_does_not_open_the_table(_app: Application) {
    // The owner sets the function's flag by hand and tries to change more
    // than the values: the trigger still refuses.
    let event = personal_event().await;
    let id = event.id;
    let error = db::query!(
        "WITH flag AS (SELECT set_config('ulb.redacting', 'on', true))
         UPDATE artifact_events SET action = 'forged' FROM flag WHERE id = {id}"
    )
    .statement()
    .await
    .expect_err("the trigger refuses a change of the action");
    assert!(error.to_string().contains("append-only"), "{error}");
}

#[laravel::test]
async fn the_runtime_role_cannot_run_the_redaction(_app: Application) {
    let event = personal_event().await;
    let id = event.id;
    db::query!("SET LOCAL ROLE ulb_runtime")
        .statement()
        .await
        .expect("role");
    let error = db::query!(
        "SELECT artifact_events_redact({id}, '[\"name\"]'::jsonb, false, 'Antrag nach Art. 17', NULL, now()::timestamp)"
    )
    .statement()
    .await
    .expect_err("the runtime role may not execute it");
    assert!(error.to_string().contains("permission denied"), "{error}");
}

#[laravel::test]
async fn the_maintenance_role_cannot_update_the_table_directly(_app: Application) {
    let event = personal_event().await;
    let id = event.id;
    db::query!("SET LOCAL ROLE ulb_maintenance")
        .statement()
        .await
        .expect("role");
    let error = db::query!(
        "WITH flag AS (SELECT set_config('ulb.redacting', 'on', true))
         UPDATE artifact_events SET before = NULL FROM flag WHERE id = {id}"
    )
    .statement()
    .await
    .expect_err("only the function may change a row");
    assert!(error.to_string().contains("permission denied"), "{error}");
}

#[laravel::test]
async fn after_a_redaction_the_event_still_cannot_be_deleted(_app: Application) {
    let event = personal_event().await;
    log::redact(request(&event, &["email"]))
        .await
        .expect("database")
        .expect("redacted");
    let id = event.id;
    let error = db::query!("DELETE FROM artifact_events WHERE id = {id}")
        .statement()
        .await
        .expect_err("a DELETE must fail");
    assert!(error.to_string().contains("append-only"), "{error}");
}

#[laravel::test]
async fn operators_redact_from_the_console(app: Application) {
    let event = personal_event().await;
    let id = event.id.to_string();
    app.command_args([
        "events:redact",
        &id,
        "--field",
        "email",
        "--blank-actor-name",
        "--reason",
        REASON,
        "--by",
        "7",
    ])
    .await
    .assert_successful();
    let after = reload(event.id).await;
    assert_eq!(value(after.after.as_ref())["email"], REDACTED);
    assert_eq!(after.actor_name, None);
    app.assert_database_has("artifact_events", json!({ "action": "redacted", "actor_id": 7 }))
        .await;

    app.command_args(["events:redact", &id, "--field", "email", "--reason", "kurz"])
        .await
        .assert_failed();
    app.command_args(["events:redact", "999999", "--field", "email", "--reason", REASON])
        .await
        .assert_failed();
}

#[laravel::test]
async fn the_flag_does_not_let_the_owner_forge_values_or_names(_app: Application) {
    let event = personal_event().await;
    let id = event.id;
    for change in [
        "after = '{\"name\": \"forged\", \"email\": \"x\", \"role\": \"staff\"}'::jsonb",
        "after = '{\"name\": \"[gelöscht]\"}'::jsonb",
        "actor_name = 'Mallory'",
        "before = NULL",
        "scope = 'space:other'",
    ] {
        let sql = format!(
            "WITH flag AS (SELECT set_config('ulb.redacting', 'on', true)) \
             UPDATE artifact_events SET {change} FROM flag WHERE id = {id}"
        );
        let result = db::transaction(async |tx| tx.query(db::sqlx::AssertSqlSafe(sql.clone())).statement().await).await;
        let error = result.expect_err("refused");
        assert!(error.to_string().contains("append-only"), "{change}: {error}");
    }
}

#[laravel::test]
async fn the_log_survives_truncate_after_the_trigger_change(_app: Application) {
    personal_event().await;
    let error = db::query!("TRUNCATE artifact_events")
        .statement()
        .await
        .expect_err("refused");
    assert!(error.to_string().contains("append-only"), "{error}");
}

#[laravel::test]
async fn only_the_maintenance_role_holds_the_grant(_app: Application) {
    let signature = "artifact_events_redact(bigint,jsonb,boolean,text,bigint,timestamp)";
    for (role, allowed) in [("ulb_maintenance", true), ("ulb_runtime", false)] {
        let granted = db::query!("SELECT has_function_privilege({role}, {signature}, 'EXECUTE')")
            .scalar::<bool>()
            .await
            .expect("database");
        assert_eq!(granted, Some(allowed), "{role}");
    }
}

#[laravel::test]
async fn a_temporary_table_cannot_stand_in_for_the_log(app: Application) {
    let event = personal_event().await;
    let id = event.id;
    db::query!("SET LOCAL ROLE ulb_maintenance")
        .statement()
        .await
        .expect("role");
    db::query!(
        "CREATE TEMP TABLE artifact_events (id bigserial PRIMARY KEY, artifact_prefix text, artifact_number bigint,
             actor_id bigint, actor_name text, action text, source text, external_id text, occurred_at timestamp,
             recorded_at timestamp, before jsonb, after jsonb, fields jsonb)"
    )
    .statement()
    .await
    .expect("temp table");
    db::query!(
        "INSERT INTO pg_temp.artifact_events (id, artifact_prefix, artifact_number, action, source, after, fields)
         VALUES ({id}, 'RX', 1, 'x', 'platform', jsonb_build_object('email', 'decoy'), '[]')"
    )
    .statement()
    .await
    .expect("decoy row");
    db::query!(
        "SELECT artifact_events_redact({id}, '[\"email\"]'::jsonb, false, 'Antrag nach Art. 17', NULL, now()::timestamp)"
    )
    .statement()
    .await
    .expect("redacted");
    let decoy = db::query!("SELECT after->>'email' FROM pg_temp.artifact_events WHERE id = {id}")
        .scalar::<String>()
        .await
        .expect("database");
    assert_eq!(decoy.as_deref(), Some("decoy"), "the temporary table was not touched");
    db::query!("DROP TABLE pg_temp.artifact_events")
        .statement()
        .await
        .expect("drop");
    db::query!("RESET ROLE").statement().await.expect("reset");
    app.assert_database_count("public.artifact_events", 2).await;
    assert_eq!(value(reload(event.id).await.after.as_ref())["email"], REDACTED);
}

#[laravel::test]
async fn the_function_refuses_a_redaction_that_changes_nothing(_app: Application) {
    let event = personal_event().await;
    log::redact(Redaction {
        fields: Vec::new(),
        blank_actor_name: true,
        ..request(&event, &[])
    })
    .await
    .expect("database")
    .expect("redacted");
    let id = event.id;
    db::query!("SET LOCAL ROLE ulb_maintenance")
        .statement()
        .await
        .expect("role");
    let error = db::query!(
        "SELECT artifact_events_redact({id}, '[]'::jsonb, true, 'Antrag nach Art. 17', NULL, now()::timestamp)"
    )
    .statement()
    .await
    .expect_err("the name is blank already");
    assert!(error.to_string().contains("nothing to redact"), "{error}");
}

#[laravel::test]
async fn a_redaction_gives_the_caller_its_own_role_back(_app: Application) {
    let event = personal_event().await;
    let role = format!("ulb_test_{}", event.id);
    for sql in [
        format!("CREATE ROLE {role} NOLOGIN"),
        format!("GRANT SELECT, INSERT ON artifact_events TO {role}"),
        format!("GRANT ulb_maintenance TO {role}"),
        format!("SET LOCAL ROLE {role}"),
    ] {
        db::transaction(async |tx| tx.query(db::sqlx::AssertSqlSafe(sql.clone())).statement().await)
            .await
            .expect(&sql);
    }
    log::redact(request(&event, &["email"]))
        .await
        .expect("database")
        .expect("redacted");
    let current = db::query!("SELECT current_user::text")
        .scalar::<String>()
        .await
        .expect("database");
    assert_eq!(current.as_deref(), Some(role.as_str()));
}

#[laravel::test]
async fn the_redaction_event_continues_the_artifacts_current_scope(_app: Application) {
    let artifact = "RXS-1".parse().expect("valid ID");
    let event = log::append(NewEvent {
        artifact: "RXS-1".parse().expect("valid ID"),
        actor: Actor::System,
        action: "person.changed".to_owned(),
        source: PLATFORM.to_owned(),
        occurred_at_ms: None,
        external_id: None,
        before: Some(serde_json::json!({ "name": "Jane Roe" })),
        after: Some(serde_json::json!({ "name": "Jane Doe" })),
        scope: Some("space:a".to_owned()),
    })
    .await
    .expect("database")
    .expect("valid event");
    log::moved(artifact, Actor::System, "space:a", "space:b")
        .await
        .expect("database")
        .expect("move");

    let id = log::redact(request(&event, &["name"]))
        .await
        .expect("database")
        .expect("redacted");

    assert_eq!(
        reload(id).await.scope.as_deref(),
        Some("space:b"),
        "the artifact is in space:b now"
    );
    assert_eq!(
        reload(event.id).await.scope.as_deref(),
        Some("space:a"),
        "the redacted event keeps its scope"
    );
    let next = |scope: &str| NewEvent {
        artifact: "RXS-1".parse().expect("valid ID"),
        actor: Actor::System,
        action: "person.changed".to_owned(),
        source: PLATFORM.to_owned(),
        occurred_at_ms: None,
        external_id: None,
        before: None,
        after: Some(serde_json::json!({ "role": "staff" })),
        scope: Some(scope.to_owned()),
    };
    let stale = log::append(next("space:a")).await.expect("database");
    assert!(
        matches!(stale, Err(AppendError::Rule(_))),
        "an event in the old scope stays refused"
    );
    log::append(next("space:b"))
        .await
        .expect("database")
        .expect("current scope");
}
