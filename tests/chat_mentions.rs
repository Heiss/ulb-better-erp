//! Mentions in the chat (#31, CHT-05): `@` names team members the writer
//! sees, each gets an in-app notification, listed in `chat.mentions.index`
//! and marked read with `chat.mentions.read`. The pure rule
//! (`rules::check_mentions`) is tested in the crate `ulb-bundle-chat`.

mod doors;

use app::bundles::chat::ChatMention;
use app::models::User;
use app::org::{OrgUnit, OrgUnitKind, OrgUnitMember};
use app::registry::set_switch;
use app::spaces::Space;
use laravel::model::create;
use laravel::testing::TestResponse;
use laravel::testing::prelude::*;
use serde_json::Value;

/// A team with its space and two members, a member of an isolated
/// institute who cannot see the space, and a member of the root who sees
/// the space but not the persons of its team.
struct Fixture {
    space: Space,
    ada: User,
    grace: User,
    stranger: User,
    above: User,
}

async fn kind(key: &str, isolated: bool, owns_services: bool) -> laravel::Result<OrgUnitKind> {
    create!(OrgUnitKind {
        key: key,
        label: key,
        isolated: isolated,
        owns_services: owns_services
    })
    .await
}

async fn unit(parent: Option<&OrgUnit>, kind: &OrgUnitKind, name: &str) -> laravel::Result<OrgUnit> {
    create!(OrgUnit {
        parent_id: parent.map(|p| p.id),
        kind_id: kind.id,
        name: name
    })
    .await
}

async fn join(unit: &OrgUnit, name: &str) -> laravel::Result<User> {
    let mut user = User::factory().create().await?;
    laravel::model::update!(user { name: name }).await?;
    create!(OrgUnitMember {
        org_unit_id: unit.id,
        user_id: user.id
    })
    .await?;
    Ok(user)
}

async fn fixture() -> laravel::Result<Fixture> {
    let top = kind("directorate", false, false).await?;
    let team_kind = kind("team", false, true).await?;
    let institute_kind = kind("institute", true, false).await?;
    let root = unit(None, &top, "Organisation").await?;
    let team = unit(Some(&root), &team_kind, "Team Discovery").await?;
    let institute = unit(Some(&root), &institute_kind, "Institut").await?;
    let institute_team = unit(Some(&institute), &team_kind, "Institutsteam").await?;
    let space = create!(Space {
        team_id: team.id,
        name: "Discovery",
        class: "V2"
    })
    .await?;
    Ok(Fixture {
        ada: join(&team, "Ada").await?,
        grace: join(&team, "Grace Hopper").await?,
        stranger: join(&institute_team, "Fremd").await?,
        above: join(&root, "Leitung oben").await?,
        space,
    })
}

async fn post(app: &Application, user: &User, space: &Space, body: Value) -> TestResponse {
    app.post(format!("/api/spaces/{}/chat/messages", space.id))
        .acting_as(user)
        .json(body)
        .await
}

async fn mentions(app: &Application, user: &User) -> Value {
    app.get("/api/chat/mentions").acting_as(user).await.assert_ok().json()
}

#[laravel::test]
async fn a_mention_notifies_the_person_until_read(app: Application) -> laravel::Result<()> {
    let f = fixture().await?;
    post(
        &app,
        &f.ada,
        &f.space,
        json!({ "body": "@Grace Hopper schaust du drauf?", "mentions": [f.grace.id] }),
    )
    .await
    .assert_created();
    let list = mentions(&app, &f.grace).await;
    assert_eq!(list.as_array().map(Vec::len), Some(1), "{list}");
    assert_eq!(list[0]["space_id"], f.space.id);
    assert_eq!(list[0]["space"], "Discovery");
    assert_eq!(list[0]["message"]["body"], "@Grace Hopper schaust du drauf?");
    assert_eq!(list[0]["message"]["author"], "Ada");
    assert_eq!(list[0]["read"], false);
    assert_eq!(mentions(&app, &f.ada).await, json!([]), "the writer is not notified");

    let id = list[0]["id"].as_u64().unwrap();
    // Someone else's mention: 404, as for an unknown one.
    app.post(format!("/api/chat/mentions/{id}/read"))
        .acting_as(&f.ada)
        .json(json!({}))
        .await
        .assert_not_found();
    app.post("/api/chat/mentions/999999/read")
        .acting_as(&f.grace)
        .json(json!({}))
        .await
        .assert_not_found();
    app.post(format!("/api/chat/mentions/{id}/read"))
        .acting_as(&f.grace)
        .json(json!({}))
        .await
        .assert_ok()
        .assert_json(json!({ "id": id, "read": true }));
    assert_eq!(mentions(&app, &f.grace).await[0]["read"], true);
    // Marking it again changes nothing.
    app.post(format!("/api/chat/mentions/{id}/read"))
        .acting_as(&f.grace)
        .json(json!({}))
        .await
        .assert_ok();
    Ok(())
}

#[laravel::test]
async fn mentions_outside_the_team_or_the_text_are_refused(app: Application) -> laravel::Result<()> {
    let f = fixture().await?;
    for (body, ids) in [
        ("@Fremd hallo", vec![f.stranger.id]),
        ("@Leitung oben hallo", vec![f.above.id]),
        ("Grace ohne at", vec![f.grace.id]),
        ("@Niemand", vec![999_999]),
    ] {
        post(&app, &f.ada, &f.space, json!({ "body": body, "mentions": ids }))
            .await
            .assert_unprocessable();
    }
    assert_eq!(ChatMention::query().count().await?, 0);
    assert_eq!(
        app::bundles::chat::ChatMessage::query().count().await?,
        0,
        "a refused mention stores no message"
    );
    Ok(())
}

#[laravel::test]
async fn only_who_sees_the_team_mentions_and_is_offered_persons(app: Application) -> laravel::Result<()> {
    let f = fixture().await?;
    let path = format!("/api/spaces/{}/chat/members", f.space.id);
    app.get(&path).acting_as(&f.ada).await.assert_ok().assert_json(json!([
        { "id": f.ada.id, "name": "Ada" },
        { "id": f.grace.id, "name": "Grace Hopper" },
    ]));
    // Sees the space, not its team's persons: nobody to mention.
    app.get(&path)
        .acting_as(&f.above)
        .await
        .assert_ok()
        .assert_json(json!([]));
    post(
        &app,
        &f.above,
        &f.space,
        json!({ "body": "@Ada bitte", "mentions": [f.ada.id] }),
    )
    .await
    .assert_unprocessable();
    // Does not see the space at all.
    app.get(&path).acting_as(&f.stranger).await.assert_not_found();
    // A disabled account is not offered.
    let mut grace = f.grace.clone();
    laravel::model::update!(grace {
        disabled_at: Some(laravel::now())
    })
    .await?;
    let names = app.get(&path).acting_as(&f.ada).await.assert_ok().json();
    assert!(!names.to_string().contains("Grace"), "{names}");
    Ok(())
}

#[laravel::test]
async fn a_mention_hides_its_author_from_who_does_not_see_the_team(app: Application) -> laravel::Result<()> {
    let f = fixture().await?;
    post(
        &app,
        &f.ada,
        &f.space,
        json!({ "body": "@Grace Hopper hallo", "mentions": [f.grace.id] }),
    )
    .await
    .assert_created();
    let mention = ChatMention::query().first().await?.unwrap();
    // The same mention row, listed for a reader of the space who does not
    // see the team's persons (moved to them here: the rule, not the route,
    // is under test).
    let mut moved = mention.clone();
    laravel::model::update!(moved { user_id: f.above.id }).await?;
    let list = mentions(&app, &f.above).await;
    assert_eq!(list[0]["message"]["body"], "@Grace Hopper hallo");
    assert_eq!(list[0]["message"]["author"], Value::Null);
    assert_eq!(list[0]["message"]["author_id"], Value::Null);
    assert!(!list.to_string().contains("\"Ada\""), "{list}");
    Ok(())
}

#[laravel::test]
async fn mentions_vanish_with_the_space_or_the_switch(app: Application) -> laravel::Result<()> {
    let f = fixture().await?;
    post(
        &app,
        &f.ada,
        &f.space,
        json!({ "body": "@Grace Hopper", "mentions": [f.grace.id] }),
    )
    .await
    .assert_created();
    let id = ChatMention::query().first().await?.unwrap().id;
    set_switch("chat", f.space.id, false).await?;
    assert_eq!(mentions(&app, &f.grace).await, json!([]));
    app.post(format!("/api/chat/mentions/{id}/read"))
        .acting_as(&f.grace)
        .json(json!({}))
        .await
        .assert_forbidden();
    set_switch("chat", f.space.id, true).await?;
    assert_eq!(mentions(&app, &f.grace).await.as_array().map(Vec::len), Some(1));
    // Moved out of the team (and so out of sight of the space): gone.
    OrgUnitMember::query()
        .filter(OrgUnitMember::user_id.eq(f.grace.id))
        .delete()
        .await?;
    assert_eq!(mentions(&app, &f.grace).await, json!([]));
    app.post(format!("/api/chat/mentions/{id}/read"))
        .acting_as(&f.grace)
        .json(json!({}))
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn rest_and_mcp_answer_alike(app: Application) -> laravel::Result<()> {
    let f = fixture().await?;
    let store = app::registry::command("chat.messages.store").unwrap();
    let members = app::registry::command("chat.members").unwrap();
    let index = app::registry::command("chat.mentions.index").unwrap();
    let read = app::registry::command("chat.mentions.read").unwrap();
    for door in ["rest", "mcp"] {
        let input =
            json!({ "space_id": f.space.id, "body": format!("@Grace Hopper {door}"), "mentions": [f.grace.id] });
        let (status, answer) = if door == "rest" {
            doors::rest(&app, &f.ada, store, &input).await
        } else {
            doors::tool(&app, &f.ada, store, &input).await
        };
        assert_eq!(status, 201, "{answer}");
    }
    let space = json!({ "space_id": f.space.id });
    assert_eq!(
        doors::rest(&app, &f.ada, members, &space).await,
        doors::tool(&app, &f.ada, members, &space).await
    );
    let by_rest = doors::rest(&app, &f.grace, index, &json!({})).await;
    assert_eq!(by_rest, doors::tool(&app, &f.grace, index, &json!({})).await);
    assert_eq!(by_rest.1.as_array().map(Vec::len), Some(2));
    let first = json!({ "mention_id": by_rest.1[0]["id"] });
    let second = json!({ "mention_id": by_rest.1[1]["id"] });
    assert_eq!(doors::rest(&app, &f.grace, read, &first).await.0, 200);
    assert_eq!(doors::tool(&app, &f.grace, read, &second).await.0, 200);
    // Refusals agree too.
    assert_eq!(doors::rest(&app, &f.ada, read, &first).await.0, 404);
    assert_eq!(doors::tool(&app, &f.ada, read, &first).await.0, 404);
    assert_eq!(doors::rest(&app, &f.stranger, members, &space).await.0, 404);
    assert_eq!(doors::tool(&app, &f.stranger, members, &space).await.0, 404);
    Ok(())
}
