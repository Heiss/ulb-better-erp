//! Zone V3 of the two zones (#16, okf/architecture/zones.md): the network
//! filter, the second factor once per session, the band and the link back
//! to zone N. Only the V3 build compiles these tests:
//! `cargo test --features zone-v3 --test zones_v3`.
#![cfg(feature = "zone-v3")]

use app::models::User;
use app::zones::{SESSION_KEY, ZoneSecondFactor, enrol};
use laravel::testing::prelude::*;
use serde_json::json;
use ulb_core::zone::{Secret, step_at};

const OUTSIDE: [u8; 4] = [203, 0, 113, 7];
const INSIDE: [u8; 4] = [127, 0, 0, 1];

async fn staff() -> User {
    User::factory().create().await.expect("account")
}

/// The code of the current time step.
fn code(secret: &Secret) -> String {
    let now = u64::try_from(laravel::now().timestamp().as_second()).expect("after 1970");
    format!("{:06}", secret.code(step_at(now)))
}

/// A code of a step far from now, so it is wrong.
fn wrong(secret: &Secret) -> String {
    format!("{:06}", secret.code(7))
}

fn session_with_pass(user: &User) -> serde_json::Value {
    json!({ "zone_v3": { "factor_user": user.id } })
}

#[test]
fn this_build_is_zone_v3_and_the_session_key_is_nested() {
    assert_eq!(app::zones::ZONE, ulb_core::Zone::V3);
    assert_eq!(SESSION_KEY, "zone_v3.factor_user");
}

#[laravel::test]
async fn every_address_outside_the_networks_is_refused(app: Application) {
    let user = staff().await;
    for path in ["/login", "/", "/zone/second-factor", "/api/org/units", "/no-such-page"] {
        app.get(path).with_ip(OUTSIDE).await.assert_forbidden();
        app.get(path)
            .acting_as(&user)
            .with_session(session_with_pass(&user))
            .with_ip(OUTSIDE)
            .await
            .assert_forbidden();
    }
    app.post("/mcp")
        .acting_as(&user)
        .with_ip(OUTSIDE)
        .await
        .assert_forbidden();
    app.post("/login")
        .form([("email", "a@example.test"), ("password", "x")])
        .with_ip(OUTSIDE)
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn the_health_check_answers_everyone(app: Application) {
    app.get("/up").with_ip(OUTSIDE).await.assert_ok();
}

#[laravel::test]
async fn the_sign_in_page_shows_the_band_inside_the_networks(app: Application) {
    app.get("/login")
        .with_ip(INSIDE)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("zone", "v3")
        .equals("zoneLink", serde_json::Value::Null);
}

#[laravel::test]
async fn a_signed_in_person_is_asked_for_the_second_factor(app: Application) {
    let user = staff().await;
    for path in ["/", "/assigned", "/spaces/1"] {
        app.get(path)
            .acting_as(&user)
            .await
            .assert_redirect_to("/zone/second-factor");
    }
    app.get("/api/org/units").acting_as(&user).await.assert_forbidden();
    app.post("/mcp").acting_as(&user).await.assert_forbidden();
    app.post("/logout").acting_as(&user).await.assert_redirect();
}

#[laravel::test]
async fn the_page_says_whether_an_operator_enrolled_the_person(app: Application) {
    let user = staff().await;
    app.get("/zone/second-factor")
        .acting_as(&user)
        .await
        .assert_ok()
        .assert_inertia()
        .component("zones/SecondFactor")
        .equals("enrolled", false)
        .equals("zone", "v3");
    enrol(user.id).await.expect("enrol");
    app.get("/zone/second-factor")
        .acting_as(&user)
        .await
        .assert_inertia()
        .equals("enrolled", true);
}

#[laravel::test]
async fn without_enrolment_no_code_passes(app: Application) {
    let user = staff().await;
    app.post("/zone/second-factor")
        .acting_as(&user)
        .form([("code", "123456")])
        .await
        .assert_invalid(&["code"]);
}

#[laravel::test]
async fn the_right_code_opens_the_zone_for_this_session(app: Application) {
    app.freeze_second();
    let user = staff().await;
    let secret = enrol(user.id).await.expect("enrol");
    app.post("/zone/second-factor")
        .acting_as(&user)
        .form([("code", wrong(&secret).as_str())])
        .await
        .assert_invalid_messages(&[("code", app::zones::WRONG)]);

    let passed = app
        .post("/zone/second-factor")
        .acting_as(&user)
        .form([("code", code(&secret).as_str())])
        .await;
    passed.assert_redirect_to("/").assert_session_has(SESSION_KEY, user.id);

    app.get("/")
        .acting_as(&user)
        .with_cookies_from(&passed)
        .await
        .assert_ok()
        .assert_inertia()
        .equals("zone", "v3")
        .equals("zoneLink", "http://localhost:8000");
    app.get("/zone/second-factor")
        .acting_as(&user)
        .with_cookies_from(&passed)
        .await
        .assert_redirect_to("/");
}

#[laravel::test]
async fn a_code_works_only_once(app: Application) {
    app.freeze_second();
    let user = staff().await;
    let secret = enrol(user.id).await.expect("enrol");
    let code = code(&secret);
    app.post("/zone/second-factor")
        .acting_as(&user)
        .form([("code", code.as_str())])
        .await
        .assert_redirect_to("/");
    app.post("/zone/second-factor")
        .acting_as(&user)
        .form([("code", code.as_str())])
        .await
        .assert_invalid(&["code"]);
}

#[laravel::test]
async fn the_pass_of_one_person_does_not_count_for_another(app: Application) {
    let (first, second) = (staff().await, staff().await);
    app.get("/")
        .acting_as(&second)
        .with_session(session_with_pass(&first))
        .await
        .assert_redirect_to("/zone/second-factor");
    app.get("/")
        .acting_as(&first)
        .with_session(session_with_pass(&first))
        .await
        .assert_ok();
}

#[laravel::test]
async fn guessing_is_limited_to_five_codes_a_minute(app: Application) {
    let user = staff().await;
    let secret = enrol(user.id).await.expect("enrol");
    for _ in 0..5 {
        app.post("/zone/second-factor")
            .acting_as(&user)
            .form([("code", wrong(&secret).as_str())])
            .await
            .assert_invalid(&["code"]);
    }
    app.post("/zone/second-factor")
        .acting_as(&user)
        .form([("code", code(&secret).as_str())])
        .await
        .assert_too_many_requests();
}

#[laravel::test]
async fn the_operator_enrols_and_renews_with_the_console(app: Application) {
    let user = staff().await;
    app.command_args(["zone:second-factor", &user.email.to_uppercase()])
        .await
        .assert_successful()
        .assert_output_contains("otpauth://totp/ULB%20ERP%20V3:")
        .assert_output_contains("Secret: ");
    let first = ZoneSecondFactor::first_where(ZoneSecondFactor::user_id.eq(user.id))
        .await
        .expect("query")
        .expect("enrolled");
    app.command_args(["zone:second-factor", &user.email])
        .await
        .assert_successful();
    let renewed = ZoneSecondFactor::first_where(ZoneSecondFactor::user_id.eq(user.id))
        .await
        .expect("query")
        .expect("enrolled");
    assert_eq!(first.id, renewed.id);
    assert_ne!(*first.secret, *renewed.secret);
    app.command_args(["zone:second-factor", "nobody@example.test"])
        .await
        .assert_failed()
        .assert_error_output_contains("No account");
}

#[laravel::test]
async fn the_secret_is_stored_encrypted(app: Application) {
    let user = staff().await;
    let secret = enrol(user.id).await.expect("enrol");
    app.assert_database_missing("zone_second_factors", json!({ "secret": secret.to_base32() }))
        .await;
    app.assert_database_has("zone_second_factors", json!({ "user_id": user.id }))
        .await;
}

#[test]
#[should_panic(expected = "zone V3 needs `ZONE_V3_ALLOWED_IPS`")]
fn zone_v3_does_not_start_without_its_networks() {
    let _app = app::testing::configure().with_env("ZONE_V3_ALLOWED_IPS", "").create();
}

#[test]
#[should_panic(expected = "admits every address")]
fn zone_v3_does_not_start_open_to_every_address() {
    let _app = app::testing::configure()
        .with_env("ZONE_V3_ALLOWED_IPS", "0.0.0.0/0")
        .create();
}

#[test]
#[should_panic(expected = "`ZONE_V3_URL` belongs to zone N, not to zone V3")]
fn zone_v3_holds_no_setting_of_zone_n() {
    let _app = app::testing::configure()
        .with_env("ZONE_V3_URL", "https://v3.example.test")
        .create();
}

// --- Trusted proxies (#160, Z11)

/// The proxy of these tests; outside the allowed networks, as required.
const PROXY: [u8; 4] = [10, 9, 0, 2];

fn behind_the_proxy() -> Application {
    app::testing::configure()
        .with_env("TRUSTED_PROXIES", "10.9.0.2")
        .create()
}

#[laravel::test(app = behind_the_proxy)]
async fn a_forged_header_from_outside_does_not_open_the_networks(app: Application) {
    for forged in ["127.0.0.1", "127.0.0.1, 10.9.0.2", "::1"] {
        app.get("/login")
            .with_ip(OUTSIDE)
            .header("x-forwarded-for", forged)
            .await
            .assert_forbidden();
    }
}

#[laravel::test(app = behind_the_proxy)]
async fn behind_the_proxy_the_client_the_proxy_saw_counts(app: Application) {
    app.get("/login")
        .with_ip(PROXY)
        .header("x-forwarded-for", "127.0.0.1")
        .await
        .assert_ok();
    app.get("/login")
        .with_ip(PROXY)
        .header("x-forwarded-for", "203.0.113.7")
        .await
        .assert_forbidden();
    // The client controls only the entries before the one the proxy adds.
    app.get("/login")
        .with_ip(PROXY)
        .header("x-forwarded-for", "127.0.0.1, 203.0.113.7")
        .await
        .assert_forbidden();
}

#[laravel::test(app = behind_the_proxy)]
async fn a_request_without_the_header_counts_as_the_proxy_and_is_refused(app: Application) {
    app.get("/login").with_ip(PROXY).await.assert_forbidden();
}

#[test]
#[should_panic(expected = "the proxy `127.0.0.1` lies in `ZONE_V3_ALLOWED_IPS`")]
fn a_proxy_inside_the_networks_stops_the_start() {
    let _app = app::testing::configure()
        .with_env("TRUSTED_PROXIES", "127.0.0.1")
        .create();
}
