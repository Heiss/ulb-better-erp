//! Bundle mail-gateway, slice #42 (SVC-05): the platform's appointments go
//! into the calendar of a function account through the EWS adapter, and
//! follow every change and the cancellation. Laravel's HTTP fake plays an
//! Exchange with an in-memory calendar; nothing leaves the machine. The
//! request and answer codec is tested in the crate `ulb-bundle-mail-gateway`.

use std::sync::{Arc, Mutex};

use app::bundles::mail_gateway::{self as gateway, MailAppointment};
use app::outbox::{self, OutboxEntry, Recorded};
use laravel::db;
use laravel::http::client::{self, Request};
use laravel::testing::prelude::*;
use serde_json::json;
use ulb_bundle_mail_gateway::address::Address;
use ulb_bundle_mail_gateway::calendar::Appointment;

#[path = "admission/mod.rs"]
mod admission;
mod doors;

/// The EWS password of the test applications, made at run time.
fn ews_password() -> String {
    format!("pw-{}", std::process::id())
}

/// An application whose gateway writes appointments into the calendar of
/// `termine@ulb.example` at `https://exchange.test/EWS/Exchange.asmx`.
fn with_calendar() -> Application {
    app::testing::configure()
        .with_env("MAIL_GATEWAY_EWS_URL", "https://exchange.test/EWS/Exchange.asmx")
        .with_env("MAIL_GATEWAY_EWS_USERNAME", "svc-platform")
        .with_env("MAIL_GATEWAY_EWS_PASSWORD", ews_password())
        .with_env("MAIL_GATEWAY_CALENDAR", "termine@ulb.example")
        .create()
}

// --- A fake Exchange calendar ------------------------------------------------

/// One item in the fake calendar.
#[derive(Debug, Clone)]
struct Item {
    id: String,
    key: String,
    subject: String,
    attendees: usize,
}

/// The fake calendar of the function account and what it was asked.
#[derive(Debug, Default)]
struct Exchange {
    items: Vec<Item>,
    /// The request names, in order (`FindItem`, `CreateItem`, ...).
    requests: Vec<String>,
    created: u32,
    /// The next create goes through, but its answer is lost (HTTP 503).
    lose_next_create: bool,
    /// The response code every request gets instead of an answer.
    fail_with: Option<&'static str>,
}

type Calendar = Arc<Mutex<Exchange>>;

const NS: &str = "xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" \
    xmlns:m=\"http://schemas.microsoft.com/exchange/services/2006/messages\" \
    xmlns:t=\"http://schemas.microsoft.com/exchange/services/2006/types\"";

fn response(name: &str, code: &str, inner: &str) -> String {
    let class = if code == "NoError" { "Success" } else { "Error" };
    format!(
        "<s:Envelope {NS}><s:Body><m:{name}Response><m:ResponseMessages>\
         <m:{name}ResponseMessage ResponseClass=\"{class}\"><m:MessageText>{code}</m:MessageText>\
         <m:ResponseCode>{code}</m:ResponseCode>{inner}</m:{name}ResponseMessage>\
         </m:ResponseMessages></m:{name}Response></s:Body></s:Envelope>"
    )
}

/// The text between `start` and the next `end` in `body`.
fn between<'a>(body: &'a str, start: &str, end: &str) -> &'a str {
    body.split(start)
        .nth(1)
        .and_then(|rest| rest.split(end).next())
        .unwrap_or_default()
}

fn item_xml(id: &str) -> String {
    format!("<m:Items><t:CalendarItem><t:ItemId Id=\"{id}\" ChangeKey=\"c\"/></t:CalendarItem></m:Items>")
}

/// Exchange's answer to `body`; `None` for an answer that is lost.
fn answer(exchange: &mut Exchange, body: &str) -> Option<String> {
    let name = ["FindItem", "CreateItem", "UpdateItem", "DeleteItem"]
        .into_iter()
        .find(|name| body.contains(&format!("<m:{name}")))
        .unwrap_or_else(|| panic!("the platform sent another request: {body}"));
    exchange.requests.push(name.to_owned());
    if let Some(code) = exchange.fail_with {
        return Some(response(name, code, ""));
    }
    let id = between(body, "<t:ItemId Id=\"", "\"").to_owned();
    let position = exchange.items.iter().position(|item| item.id == id);
    Some(match name {
        "FindItem" => {
            // Generic: the platform reads nothing of a calendar but its own key.
            assert!(
                body.contains("<m:Restriction><t:IsEqualTo><t:ExtendedFieldURI") && body.contains("Id=\"calendar\""),
                "an unrestricted search: {body}"
            );
            let key = between(body, "<t:Constant Value=\"", "\"");
            let found = exchange
                .items
                .iter()
                .find(|item| item.key == key)
                .map(|item| format!("<t:CalendarItem><t:ItemId Id=\"{}\"/></t:CalendarItem>", item.id))
                .unwrap_or_default();
            response(
                name,
                "NoError",
                &format!("<m:RootFolder><t:Items>{found}</t:Items></m:RootFolder>"),
            )
        }
        "CreateItem" => {
            exchange.created += 1;
            let item = Item {
                id: format!("CAL-{}", exchange.created),
                key: between(body, "<t:Value>", "</t:Value>").to_owned(),
                subject: between(body, "<t:Subject>", "</t:Subject>").to_owned(),
                attendees: body.matches("<t:Attendee>").count(),
            };
            let xml = item_xml(&item.id);
            exchange.items.push(item);
            if std::mem::take(&mut exchange.lose_next_create) {
                return None;
            }
            response(name, "NoError", &xml)
        }
        "UpdateItem" => match position {
            Some(index) => {
                let item = &mut exchange.items[index];
                item.subject = between(body, "<t:Subject>", "</t:Subject>").to_owned();
                item.attendees = body.matches("<t:Attendee>").count();
                response(name, "NoError", &item_xml(&id))
            }
            None => response(name, "ErrorItemNotFound", ""),
        },
        _ => match position {
            Some(index) => {
                exchange.items.remove(index);
                response(name, "NoError", "")
            }
            None => response(name, "ErrorItemNotFound", ""),
        },
    })
}

/// Starts the fake Exchange; it holds `items` already (made in Outlook).
fn exchange(items: Vec<Item>) -> (Calendar, client::HttpFake) {
    let calendar: Calendar = Arc::new(Mutex::new(Exchange {
        items,
        ..Exchange::default()
    }));
    let state = Arc::clone(&calendar);
    let fake = client::fake()
        .with("exchange.test/*", move |request: &Request| {
            let body = String::from_utf8_lossy(request.body()).into_owned();
            match answer(&mut state.lock().unwrap(), &body) {
                Some(answer) => client::response().status(200).body(answer),
                None => client::response().status(503).body("lost"),
            }
        })
        .prevent_stray_requests();
    (calendar, fake)
}

fn foreign() -> Item {
    Item {
        id: "OUTLOOK-1".to_owned(),
        key: String::new(),
        subject: "Fremdtermin aus Outlook".to_owned(),
        attendees: 0,
    }
}

fn subjects(calendar: &Calendar) -> Vec<String> {
    calendar
        .lock()
        .unwrap()
        .items
        .iter()
        .map(|item| item.subject.clone())
        .collect()
}

fn requests(calendar: &Calendar) -> Vec<String> {
    std::mem::take(&mut calendar.lock().unwrap().requests)
}

// --- Helpers -------------------------------------------------------------------

fn review(subject: &str) -> Appointment {
    Appointment {
        subject: subject.to_owned(),
        text: "Bitte Demo mitbringen.".to_owned(),
        start: "2026-12-14T09:00:00Z".to_owned(),
        end: "2026-12-14T10:00:00Z".to_owned(),
        location: Some("Raum 1.04".to_owned()),
        attendees: vec![
            Address::parse("max@ulb.example").unwrap(),
            Address::parse("erika@ulb.example").unwrap(),
        ],
    }
}

async fn row(key: &str) -> MailAppointment {
    gateway::find_appointment(key).await.unwrap().expect("appointment")
}

async fn entry(key: &str) -> OutboxEntry {
    db::query!("SELECT * FROM outbox_entries WHERE dedupe_key = {key}")
        .select_one_as::<OutboxEntry>()
        .await
        .unwrap()
        .unwrap_or_else(|| panic!("entry {key}"))
}

async fn entries() -> i64 {
    db::query!("SELECT COUNT(*) FROM outbox_entries")
        .scalar::<i64>()
        .await
        .unwrap()
        .unwrap_or_default()
}

// --- Behaviour -----------------------------------------------------------------

#[laravel::test(app = with_calendar)]
async fn an_appointment_reaches_the_function_calendar_and_follows_every_change(_app: Application) {
    let (calendar, _http) = exchange(vec![foreign()]);
    let recorded = gateway::schedule_appointment("cadences:review:1", &review("Sprint-Review"))
        .await
        .unwrap();
    assert!(matches!(recorded, Recorded::New(_)));
    assert_eq!(outbox::deliver_due(10).await.unwrap().done, 1);
    assert_eq!(requests(&calendar), ["FindItem", "CreateItem"]);
    assert_eq!(subjects(&calendar), ["Fremdtermin aus Outlook", "Sprint-Review"]);
    assert_eq!(calendar.lock().unwrap().items[1].attendees, 2);
    let synced = row("cadences:review:1").await;
    assert_eq!(
        (
            synced.item_id.as_deref(),
            synced.mailbox.as_deref(),
            synced.synced_version
        ),
        (Some("CAL-1"), Some("termine@ulb.example"), 1)
    );

    let mut moved = review("Sprint-Review (verschoben)");
    moved.attendees.truncate(1);
    gateway::schedule_appointment("cadences:review:1", &moved)
        .await
        .unwrap();
    assert_eq!(outbox::deliver_due(10).await.unwrap().done, 1);
    assert_eq!(requests(&calendar), ["UpdateItem"], "a known item is changed at once");
    assert_eq!(subjects(&calendar)[1], "Sprint-Review (verschoben)");
    assert_eq!(calendar.lock().unwrap().items[1].attendees, 1);

    let cancelled = gateway::cancel_appointment("cadences:review:1").await.unwrap();
    assert!(matches!(cancelled, Some(Recorded::New(_))));
    assert_eq!(outbox::deliver_due(10).await.unwrap().done, 1);
    assert_eq!(requests(&calendar), ["DeleteItem"]);
    assert_eq!(
        subjects(&calendar),
        ["Fremdtermin aus Outlook"],
        "Outlook's own entry stays"
    );
    let gone = row("cadences:review:1").await;
    assert_eq!((gone.cancelled, gone.item_id, gone.synced_version), (true, None, 3));

    // Cancelling twice records nothing; an unknown key is no appointment.
    assert!(matches!(
        gateway::cancel_appointment("cadences:review:1").await.unwrap(),
        Some(Recorded::Duplicate)
    ));
    assert!(
        gateway::cancel_appointment("cadences:review:2")
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(entries().await, 3);

    // Planned again, it comes back as a new item.
    gateway::schedule_appointment("cadences:review:1", &review("Sprint-Review"))
        .await
        .unwrap();
    assert_eq!(outbox::deliver_due(10).await.unwrap().done, 1);
    assert_eq!(requests(&calendar), ["FindItem", "CreateItem"]);
    assert_eq!(row("cadences:review:1").await.item_id.as_deref(), Some("CAL-2"));
}

#[laravel::test(app = with_calendar)]
async fn a_lost_answer_never_creates_an_appointment_twice(_app: Application) {
    let (calendar, _http) = exchange(Vec::new());
    calendar.lock().unwrap().lose_next_create = true;
    gateway::schedule_appointment("cadences:review:1", &review("Sprint-Review"))
        .await
        .unwrap();
    assert_eq!(outbox::deliver_due(10).await.unwrap().retrying, 1);
    assert_eq!(
        entry("calendar-cadences:review:1-1").await.last_error.as_deref(),
        Some("EWS HTTP 503: lost")
    );
    assert_eq!(
        row("cadences:review:1").await.last_error.as_deref(),
        Some("EWS HTTP 503: lost")
    );
    db::query!("UPDATE outbox_entries SET available_at = '2000-01-01'")
        .update()
        .await
        .unwrap();
    assert_eq!(outbox::deliver_due(10).await.unwrap().done, 1);
    assert_eq!(
        requests(&calendar),
        ["FindItem", "CreateItem", "FindItem", "UpdateItem"],
        "the second try finds the item by its key"
    );
    assert_eq!(subjects(&calendar), ["Sprint-Review"]);
    let synced = row("cadences:review:1").await;
    assert_eq!((synced.item_id.as_deref(), synced.last_error), (Some("CAL-1"), None));
}

#[laravel::test(app = with_calendar)]
async fn an_item_deleted_in_outlook_comes_back_and_a_cancel_of_it_is_done(_app: Application) {
    let (calendar, _http) = exchange(Vec::new());
    gateway::schedule_appointment("cadences:review:1", &review("Sprint-Review"))
        .await
        .unwrap();
    outbox::deliver_due(10).await.unwrap();
    calendar.lock().unwrap().items.clear();
    requests(&calendar);
    gateway::schedule_appointment("cadences:review:1", &review("Sprint-Review neu"))
        .await
        .unwrap();
    assert_eq!(outbox::deliver_due(10).await.unwrap().done, 1);
    assert_eq!(requests(&calendar), ["UpdateItem", "CreateItem"]);
    assert_eq!(subjects(&calendar), ["Sprint-Review neu"]);
    assert_eq!(row("cadences:review:1").await.item_id.as_deref(), Some("CAL-2"));

    calendar.lock().unwrap().items.clear();
    gateway::cancel_appointment("cadences:review:1").await.unwrap();
    assert_eq!(outbox::deliver_due(10).await.unwrap().done, 1);
    assert_eq!(requests(&calendar), ["DeleteItem"]);
    assert_eq!(row("cadences:review:1").await.item_id, None);
}

#[laravel::test(app = with_calendar)]
async fn changes_before_a_delivery_go_out_once_as_the_latest_state(_app: Application) {
    let (calendar, _http) = exchange(Vec::new());
    gateway::schedule_appointment("cadences:review:1", &review("Erster Stand"))
        .await
        .unwrap();
    gateway::schedule_appointment("cadences:review:1", &review("Letzter Stand"))
        .await
        .unwrap();
    let report = outbox::deliver_due(10).await.unwrap();
    assert_eq!(report.done, 2);
    assert_eq!(
        requests(&calendar),
        ["FindItem", "CreateItem"],
        "the late entry sends nothing"
    );
    assert_eq!(subjects(&calendar), ["Letzter Stand"]);
    // Cancelled before it ever reached Exchange: nothing to delete.
    gateway::schedule_appointment("cadences:review:2", &review("Abgesagt"))
        .await
        .unwrap();
    gateway::cancel_appointment("cadences:review:2").await.unwrap();
    assert_eq!(outbox::deliver_due(10).await.unwrap().done, 2);
    assert_eq!(requests(&calendar), ["FindItem"]);
    assert_eq!(subjects(&calendar), ["Letzter Stand"]);
}

#[laravel::test(app = with_calendar)]
async fn a_bad_appointment_or_key_is_refused_before_the_outbox(_app: Application) {
    let mut backwards = review("Rückwärts");
    backwards.end = "2026-12-14T08:00:00Z".to_owned();
    for (key, appointment) in [
        ("cadences:review:1", backwards),
        ("Kein Schlüssel", review("Sprint-Review")),
    ] {
        let error = gateway::schedule_appointment(key, &appointment)
            .await
            .expect_err("refused");
        assert_eq!(error.status().as_u16(), 422, "{key}");
    }
    let error = gateway::cancel_appointment("Kein Schlüssel")
        .await
        .expect_err("refused");
    assert_eq!(error.status().as_u16(), 422);
    assert_eq!(entries().await, 0);
    assert!(gateway::find_appointment("cadences:review:1").await.unwrap().is_none());
}

#[laravel::test(app = with_calendar)]
async fn exchange_errors_retry_or_fail_and_stay_on_the_appointment(_app: Application) {
    let (calendar, _http) = exchange(Vec::new());
    calendar.lock().unwrap().fail_with = Some("ErrorServerBusy");
    gateway::schedule_appointment("cadences:busy:1", &review("Sprint-Review"))
        .await
        .unwrap();
    assert_eq!(outbox::deliver_due(10).await.unwrap().retrying, 1);
    assert_eq!(
        row("cadences:busy:1").await.last_error.as_deref(),
        Some("EWS ErrorServerBusy: ErrorServerBusy")
    );
    calendar.lock().unwrap().fail_with = Some("ErrorAccessDenied");
    gateway::schedule_appointment("cadences:denied:1", &review("Sprint-Review"))
        .await
        .unwrap();
    let report = outbox::deliver_due(10).await.unwrap();
    assert_eq!(
        report.failed, 1,
        "the function account lacks the right: the operator sees it"
    );
    assert_eq!(
        entry("calendar-cadences:denied:1-1").await.last_error.as_deref(),
        Some("EWS ErrorAccessDenied: ErrorAccessDenied")
    );
    assert!(subjects(&calendar).is_empty());
}

#[laravel::test]
async fn without_the_calendar_setting_or_with_the_bundle_off_appointments_wait(_app: Application) {
    gateway::schedule_appointment("cadences:review:1", &review("Sprint-Review"))
        .await
        .unwrap();
    assert_eq!(outbox::deliver_due(10).await.unwrap().retrying, 1);
    assert_eq!(
        entry("calendar-cadences:review:1-1").await.last_error.as_deref(),
        Some("MAIL_GATEWAY_EWS_URL is not set")
    );
    app::registry::set_switch(gateway::KEY, 0, false).await.unwrap();
    db::query!("UPDATE outbox_entries SET available_at = '2000-01-01'")
        .update()
        .await
        .unwrap();
    assert_eq!(outbox::deliver_due(10).await.unwrap().retrying, 1);
    assert_eq!(
        entry("calendar-cadences:review:1-1").await.last_error.as_deref(),
        Some("bundle `mail-gateway` is switched off")
    );
}

#[laravel::test(app = with_calendar)]
async fn the_calendar_handler_refuses_what_it_cannot_bring_to_exchange(_app: Application) {
    let _http = exchange(Vec::new());
    for (key, payload) in [
        ("calendar-bad-1", json!({ "version": 1 })),
        ("calendar-bad-2", json!({ "key": "cadences:none", "version": 1 })),
    ] {
        outbox::record(gateway::CALENDAR, key, &payload).await.unwrap();
    }
    assert_eq!(outbox::deliver_due(10).await.unwrap().failed, 2);
    assert_eq!(
        entry("calendar-bad-1").await.last_error.as_deref(),
        Some("payload names no appointment")
    );
    assert_eq!(
        entry("calendar-bad-2").await.last_error.as_deref(),
        Some("appointment `cadences:none` is gone")
    );
}

// --- The platform calendar for the operator, over REST and MCP -------------------

async fn operator() -> app::models::User {
    let user = admission::member().await;
    let root = admission::root().await;
    app::roles::give_root_role("Betrieb", |entry| entry.key == gateway::MANAGE, user.id, root.id)
        .await
        .expect("role");
    user
}

fn command(name: &str) -> &'static app::registry::Command {
    app::registry::command(name).unwrap_or_else(|| panic!("{name} is registered"))
}

#[laravel::test(app = with_calendar)]
async fn the_platform_calendar_shows_only_platform_appointments_on_both_doors(_app: Application) {
    let app = &_app;
    let (calendar, _http) = exchange(vec![foreign()]);
    let mut later = review("Retrospektive");
    later.start = "2026-12-15T09:00:00Z".to_owned();
    later.end = "2026-12-15T10:00:00Z".to_owned();
    later.location = None;
    gateway::schedule_appointment("cadences:retro:1", &later).await.unwrap();
    gateway::schedule_appointment("cadences:review:1", &review("Sprint-Review"))
        .await
        .unwrap();
    outbox::deliver_due(10).await.unwrap();
    requests(&calendar);
    gateway::cancel_appointment("cadences:retro:1").await.unwrap();
    let operator = operator().await;
    let index = command("mail_gateway.appointments.index");
    for (status, body) in [
        doors::rest(app, &operator, index, &json!({})).await,
        doors::tool(app, &operator, index, &json!({})).await,
    ] {
        assert_eq!(status, 200, "{body}");
        assert_eq!(body.as_array().map(Vec::len), Some(2), "no entry from Outlook: {body}");
        assert_eq!(body[0]["subject"], "Sprint-Review");
        assert_eq!(body[0]["attendees"], json!(["max@ulb.example", "erika@ulb.example"]));
        assert_eq!(body[0]["in_step"], true);
        assert_eq!(
            (
                body[1]["key"].clone(),
                body[1]["cancelled"].clone(),
                body[1]["in_step"].clone()
            ),
            (json!("cadences:retro:1"), json!(true), json!(false))
        );
        assert_eq!(body[1]["location"], json!(null));
    }
    assert!(requests(&calendar).is_empty(), "the list never asks Exchange");
    let (_, from) = doors::rest(app, &operator, index, &json!({ "from": "2026-12-15T00:00:00Z" })).await;
    assert_eq!(from[0]["key"], "cadences:retro:1");
    assert_eq!(from.as_array().map(Vec::len), Some(1));
    let (status, _) = doors::tool(app, &operator, index, &json!({ "from": "morgen" })).await;
    assert_eq!(status, 422);
}

#[laravel::test]
async fn without_the_key_or_with_the_switch_off_the_calendar_is_refused(_app: Application) {
    let app = &_app;
    let index = command("mail_gateway.appointments.index");
    for user in [admission::member().await, admission::lead().await] {
        assert_eq!(doors::rest(app, &user, index, &json!({})).await.0, 403);
        assert_eq!(doors::tool(app, &user, index, &json!({})).await.0, 403);
    }
    let operator = operator().await;
    app::registry::set_switch(gateway::KEY, 0, false).await.unwrap();
    assert_eq!(doors::rest(app, &operator, index, &json!({})).await.0, 403);
    assert_eq!(doors::tool(app, &operator, index, &json!({})).await.0, 403);
}

// --- Demo data -------------------------------------------------------------------

/// Generic: every demo row of the gateway reads back as a valid mail or
/// appointment, as the platform's own code reads it.
#[laravel::test]
async fn the_demo_rows_read_back_as_valid_mails_and_appointments(app: Application) {
    app.command_args(["demo:seed", "--only", "mail-gateway"])
        .await
        .assert_successful();
    let mails = app::bundles::mail_gateway::MailMessage::query().get().await.unwrap();
    assert!(!mails.is_empty());
    for row in mails {
        assert!(
            Address::parse(&row.reply_to).is_ok(),
            "reply_to of {}: {}",
            row.id,
            row.reply_to
        );
        for list in [&row.to_addresses, &row.cc_addresses] {
            serde_json::from_str::<Vec<Address>>(list).unwrap_or_else(|error| panic!("{list}: {error}"));
        }
        let inbound = gateway::load(row.id).await.unwrap().expect("loads");
        assert_eq!(inbound.mail.reply_to.as_str(), row.reply_to);
    }
    let appointments = MailAppointment::query().get().await.unwrap();
    assert_eq!(appointments.len(), 2);
    for row in appointments {
        let appointment = gateway::appointment_of(&row);
        assert_eq!(appointment.check(), Ok(()), "{}", row.key);
        assert_eq!(
            serde_json::to_string(&appointment.attendees).unwrap(),
            row.attendees,
            "attendees of {} read back unchanged",
            row.key
        );
        assert!(ulb_bundle_mail_gateway::calendar::check_key(&row.key).is_ok());
    }
}
