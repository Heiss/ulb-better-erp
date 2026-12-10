//! Demo set `mail-gateway`: a function mailbox with its read position and
//! two mails taken from it, one with an attachment, and two platform
//! appointments in the calendar of a function account (#42), one of them
//! cancelled. No mail server or Exchange is called; the addresses are of the
//! reserved domain `example.org`.

use laravel::model::create;

use super::KEY;
use laravel::db;

use super::models::{MailAppointment, MailMessage, MailboxState};
use crate::registry::demo::{DemoContext, DemoFuture, DemoSet};

/// Text of the demo attachment.
const ATTACHMENT: &str = "Titel: Bibliotheken im Wandel. Verlag: Beispielverlag, 2026.\n";

/// The demo function mailbox.
const MAILBOX: &str = "katalog@example.org";

/// Message-ID, sender name and address, subject, text, received at.
const MAILS: [(&str, &str, &str, &str, &str, &str); 2] = [
    (
        "demo-1@example.org",
        "Lena Vogt",
        "lena.vogt@example.org",
        "Fehlerhafte Signatur im Katalog",
        "Guten Tag, beim Titel \"Einführung in die Bibliothekswissenschaft\" stimmt die Signatur nicht. Viele Grüße",
        "2026-12-09T08:15:00Z",
    ),
    (
        "demo-2@example.org",
        "Jonas Brandt",
        "jonas.brandt@example.org",
        "Anschaffungsvorschlag",
        "Hallo, ich schlage das angehängte Buch zur Anschaffung vor.",
        "2026-12-09T10:42:00Z",
    ),
];

/// The demo calendar of the function account.
const CALENDAR: &str = "termine@example.org";

/// Key, subject, start, end, room, cancelled.
type DemoAppointment = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
    bool,
);

const APPOINTMENTS: [DemoAppointment; 2] = [
    (
        "demo:sprint-review:1",
        "Sprint-Review Katalogdienste",
        "2026-12-14T09:00:00Z",
        "2026-12-14T10:00:00Z",
        Some("Raum 1.04"),
        false,
    ),
    (
        "demo:retrospektive:1",
        "Retrospektive Katalogdienste",
        "2026-12-15T13:00:00Z",
        "2026-12-15T14:00:00Z",
        None,
        true,
    ),
];

inventory::submit! {
    DemoSet {
        key: KEY,
        depends_on: &[],
        description: "A function mailbox with two received mails, one with an attachment, and two appointments",
        seed: seed_mail,
    }
}

fn seed_mail(_: &DemoContext) -> DemoFuture<'_> {
    Box::pin(async {
        if MailboxState::first_where(MailboxState::address.eq(MAILBOX))
            .await?
            .is_none()
        {
            create!(MailboxState {
                address: MAILBOX,
                received_until: MAILS[1].5,
                last_polled_at: laravel::now(),
                last_error: None::<String>,
            })
            .await?;
        }
        for (position, (message_id, name, address, subject, text, received)) in MAILS.into_iter().enumerate() {
            let existing = MailMessage::query()
                .filter(MailMessage::mailbox.eq(MAILBOX) & MailMessage::message_id.eq(message_id))
                .count()
                .await?;
            if existing > 0 {
                continue;
            }
            let mail = create!(MailMessage {
                mailbox: MAILBOX,
                message_id: message_id,
                from_address: address,
                from_name: Some(name),
                reply_to: address,
                to_addresses: format!("[\"{MAILBOX}\"]"),
                cc_addresses: "[]",
                subject: subject,
                text_body: text,
                html_body: None::<String>,
                cut: false,
                in_reply_to: None::<String>,
                references: "[]",
                sent_at: None::<i64>,
                automatic: None::<String>,
                received_at: received,
            })
            .await?;
            if position == 1 {
                // `content` has no model field; the gateway writes it the same way.
                let message = mail.id.cast_signed();
                let content = ATTACHMENT.as_bytes().to_vec();
                let size = i64::try_from(content.len()).unwrap_or(i64::MAX);
                let now = laravel::now().timestamp();
                db::query!(
                    "INSERT INTO mail_gateway_attachments (message_id, position, name, content_type, size, content,
                         created_at, updated_at)
                     VALUES ({message}, 0, 'vorschlag.txt', 'text/plain', {size}, {content}, {now}, {now})"
                )
                .insert()
                .await?;
            }
        }
        seed_appointments().await
    })
}

/// Appointments as Exchange has them after a delivery: in step, the
/// cancelled one without its item. Nothing goes to the outbox.
async fn seed_appointments() -> laravel::Result<()> {
    for (index, (key, subject, start, end, location, cancelled)) in APPOINTMENTS.into_iter().enumerate() {
        if MailAppointment::first_where(MailAppointment::key.eq(key))
            .await?
            .is_some()
        {
            continue;
        }
        let item = (!cancelled).then(|| format!("demo-item-{}", index + 1));
        let version = if cancelled { 2_i64 } else { 1_i64 };
        create!(MailAppointment {
            key: key,
            subject: subject,
            text_body: "Agenda: Stand der Katalogdienste, Fragen, nächste Schritte.",
            starts_at: start,
            ends_at: end,
            location: location,
            attendees: "[\"lena.vogt@example.org\",\"jonas.brandt@example.org\"]",
            cancelled: cancelled,
            version: version,
            synced_version: version,
            item_id: item,
            mailbox: Some(CALENDAR),
            last_error: None::<String>,
        })
        .await?;
    }
    Ok(())
}
