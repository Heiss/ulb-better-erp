//! Zone N of the two zones (#16, okf/architecture/zones.md): no V3 setting,
//! no second factor, the menu entry to zone V3 for holders of
//! `zones.v3.enter` (#158). Zone V3 is tested in `tests/zones_v3.rs`, which
//! only the V3 build compiles.
#![cfg(not(feature = "zone-v3"))]

mod admission;
mod pages;

use app::identity::account::AccountKind;
use app::models::User;
use laravel::testing::prelude::*;
use serde_json::Value;

const V3: &str = "https://v3.example.test";

fn with_v3_link() -> Application {
    app::testing::configure().with_env("ZONE_V3_URL", V3).create()
}

async fn account(kind: AccountKind) -> User {
    let mut user = User::factory().create().await.expect("account");
    laravel::model::update!(user { kind: kind.as_str() })
        .await
        .expect("kind");
    user
}

#[test]
fn this_build_is_zone_n() {
    assert_eq!(app::zones::ZONE, ulb_core::Zone::N);
}

#[laravel::test]
async fn pages_show_zone_n_without_band_or_link(app: Application) {
    app.get("/")
        .acting_as(&account(AccountKind::Staff).await)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("zone", "n")
        .equals("zoneLink", Value::Null);
}

/// No page of the N build shows the band (#122): the counterpart of
/// `every_page_shows_the_band` in `tests/zones_v3.rs`.
#[laravel::test]
async fn no_page_shows_the_band(app: Application) {
    let user = account(AccountKind::Staff).await;
    let visitors = [
        pages::Visitor::guest(),
        pages::Visitor::signed_in(&user, serde_json::json!({})),
    ];
    let zones = pages::zone_of_every_page(&app, &visitors).await;
    pages::assert_every_page_in_zone(
        &zones,
        &["/login", "/", "/assigned", "/search", "/spaces/1", pages::MISSING],
        "n",
    );
}

#[laravel::test(app = with_v3_link)]
async fn holders_of_the_key_see_the_menu_entry_to_zone_v3(app: Application) {
    let holder = admission::admitted().await;
    app.get("/")
        .acting_as(&holder)
        .await
        .assert_inertia()
        .equals("zoneLink", V3);
    admission::revoke_all(&holder).await;
    app.get("/")
        .acting_as(&holder)
        .await
        .assert_inertia()
        .equals("zoneLink", Value::Null);
}

#[laravel::test(app = with_v3_link)]
async fn the_account_kind_alone_shows_no_entry(app: Application) {
    // Staff without the key: the interim rule of #16 is gone [D].
    app.get("/")
        .acting_as(&account(AccountKind::Staff).await)
        .await
        .assert_inertia()
        .equals("zoneLink", Value::Null);
    // A lead of a unit holds every key but the root-only ones.
    app.get("/")
        .acting_as(&admission::lead().await)
        .await
        .assert_inertia()
        .equals("zoneLink", Value::Null);
}

#[laravel::test(app = with_v3_link)]
async fn stakeholders_and_guests_do_not_see_it(app: Application) {
    app.get("/")
        .acting_as(&account(AccountKind::Stakeholder).await)
        .await
        .assert_inertia()
        .equals("zoneLink", Value::Null);
    app.get("/login").await.assert_inertia().equals("zoneLink", Value::Null);
}

#[test]
fn the_key_is_declared_root_only() {
    let entry = app::roles::permissions()
        .into_iter()
        .find(|entry| entry.key == ulb_core::zone::ENTER_V3)
        .expect("zones.v3.enter is declared");
    assert!(entry.root_only, "only roles of the whole organisation may carry it");
}

#[laravel::test]
async fn zone_n_has_no_second_factor(app: Application) {
    let staff = account(AccountKind::Staff).await;
    app.get("/zone/second-factor")
        .acting_as(&staff)
        .await
        .assert_not_found();
    app.post("/zone/second-factor")
        .acting_as(&staff)
        .form([("code", "123456")])
        .await
        .assert_not_found();
    app.command_args(["zone:second-factor", &staff.email])
        .await
        .assert_failed()
        .assert_error_output_contains("Zone N has no second factor");
}

#[laravel::test]
async fn zone_n_admits_every_address(app: Application) {
    app.get("/")
        .acting_as(&account(AccountKind::Staff).await)
        .with_ip([203, 0, 113, 7])
        .await
        .assert_ok();
}

#[test]
#[should_panic(expected = "`ZONE_N_API_TOKEN_FILE` belongs to zone V3, not to zone N")]
fn a_v3_credential_in_zone_n_stops_the_start() {
    let _app = app::testing::configure()
        .with_env("ZONE_N_API_TOKEN_FILE", "/run/secrets/n_api_token")
        .create();
}

#[test]
#[should_panic(expected = "`ZONE_N_API_URL` belongs to zone V3, not to zone N")]
fn the_api_address_of_zone_n_is_a_v3_setting_too() {
    // #213: zone N holds no V3 setting, this one included.
    let _app = app::testing::configure()
        .with_env("ZONE_N_API_URL", "http://10.0.0.1:8000")
        .create();
}

#[laravel::test]
async fn zone_n_does_not_call_its_own_api_from_the_console(app: Application) {
    app.command_args(["zone:n-api", "/api/org/kinds"])
        .await
        .assert_failed()
        .assert_error_output_contains("run this in zone V3");
}

#[test]
#[should_panic(expected = "`ZONE_V3_ALLOWED_IPS` belongs to zone V3, not to zone N")]
fn the_networks_of_zone_v3_in_zone_n_stop_the_start() {
    let _app = app::testing::configure()
        .with_env("ZONE_V3_ALLOWED_IPS", "10.0.0.0/8")
        .create();
}

#[test]
#[should_panic(expected = "`ZONE_V3_URL` must be an https:// address")]
fn a_plain_http_link_to_zone_v3_stops_the_start() {
    let _app = app::testing::configure()
        .with_env("ZONE_V3_URL", "http://v3.example.test")
        .create();
}

/// Every environment that starts the V3 build sets every setting zone V3
/// requires; otherwise that job or container fails at the start. Covers the
/// workflows and `compose.yaml`, as YAML keys (`NAME: value`, one block)
/// and as one command line (`-e NAME=value`). Found twice when #159 made
/// `ZONE_N_API_TOKEN_FILE` required: the V3 E2E run (#122) and the image
/// check (#160).
#[test]
fn every_v3_environment_in_ci_and_compose_sets_every_required_v3_setting() {
    let required: Vec<&str> = ulb_core::zone::SETTINGS
        .iter()
        .filter(|(_, zone, required)| *zone == ulb_core::Zone::V3 && *required)
        .map(|(name, ..)| *name)
        .collect();
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(".github/workflows")
        .expect("workflows")
        .map(|entry| entry.expect("entry").path())
        .collect();
    files.push("compose.yaml".into());
    let (mut blocks, mut command_lines) = (0, 0);
    for path in files {
        let text = std::fs::read_to_string(&path).expect("file");
        let lines: Vec<&str> = text.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            let at = format!("{}:{}", path.display(), index + 1);
            if line.contains("ZONE_V3_ALLOWED_IPS=") {
                for name in &required {
                    assert!(
                        line.contains(&format!("{name}=")),
                        "{at}: a V3 command line without `{name}`"
                    );
                }
                command_lines += 1;
            }
            if !line.trim_start().starts_with("ZONE_V3_ALLOWED_IPS:") {
                continue;
            }
            let indent = line.len() - line.trim_start().len();
            let same_block = |other: &&&str| {
                let trimmed = other.trim_start();
                trimmed.starts_with('#') || other.len() - trimmed.len() == indent
            };
            let before = lines[..index].iter().rev().take_while(same_block);
            let after = lines[index..].iter().take_while(same_block);
            let block: Vec<&str> = before.chain(after).map(|line| line.trim_start()).collect();
            for name in &required {
                assert!(
                    block.iter().any(|line| line.starts_with(&format!("{name}:"))),
                    "{at}: a V3 environment without `{name}`"
                );
            }
            blocks += 1;
        }
    }
    assert!(blocks >= 3, "E2E start, E2E run and compose");
    assert!(command_lines >= 1, "the image check");
}
