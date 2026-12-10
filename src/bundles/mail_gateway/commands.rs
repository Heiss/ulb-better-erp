//! The gateway's operator commands over REST and MCP: the taken mails, the
//! read state of the mailboxes, a poll now, a test mail, and the
//! platform's appointments with the state of their copy in Exchange. All of them
//! need the root-only key `mail_gateway.manage` (`403` without it): the
//! mails hold requesters' personal data, and a test mail goes to any
//! address. The bundle has no space, so only the instance switch counts.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use ulb_bundle_mail_gateway::address::Address;

use super::{KEY, MailAppointment, MailAttachment, MailMessage, MailboxState, appointment_of, poll, send_template};
use crate::models::User;
use crate::org::load_tree;
use crate::outbox::Recorded;
use crate::registry::{Call, Command, CommandFuture, CommandSpace, Method, SpaceOf, to_json};
use crate::roles::PermissionEntry;

/// The key that lets an operator see taken mails and send test mails.
pub const MANAGE: &str = "mail_gateway.manage";

/// Mails per page of `mail_gateway.messages.index`.
pub const PAGE: u64 = 50;

inventory::submit! {
    PermissionEntry {
        key: MANAGE,
        root_only: true,
        description: "See mails taken from function mailboxes, poll them and send test mails (only on roles of the \
            root unit).",
    }
}

/// `403` unless `user` holds [`MANAGE`] on the root unit.
async fn require_manage(user: &User) -> laravel::Result<()> {
    let tree = load_tree().await?;
    let root = tree
        .root()
        .ok_or_else(|| laravel::abort_with(403, "no organisation yet"))?;
    crate::roles::actor(user.id)
        .await?
        .require(&tree, MANAGE, root)
        .map_err(|error| crate::roles::refused(&error))
}

inventory::submit! {
    Command {
        bundle: KEY, name: "mail_gateway.messages.index", method: Method::Get, path: "/api/mail-gateway/messages",
        status: 200,
        description: "The mails taken from the function mailboxes, newest first, 50 per page; `before` pages back. \
            Sender, subject, times, robot reason and attachment count, no bodies. Needs mail_gateway.manage.",
        input_schema: || json!({
            "type": "object",
            "properties": { "before": { "type": "integer", "minimum": 1 } },
            "additionalProperties": false,
        }),
        run: messages_index,
    }
}
inventory::submit! { CommandSpace { command: "mail_gateway.messages.index", space: SpaceOf::Instance } }

inventory::submit! {
    Command {
        bundle: KEY, name: "mail_gateway.mailboxes.index", method: Method::Get, path: "/api/mail-gateway/mailboxes",
        status: 200,
        description: "The function mailboxes with their watermark, last poll and last error. Needs \
            mail_gateway.manage.",
        input_schema: || json!({ "type": "object", "additionalProperties": false }),
        run: mailboxes_index,
    }
}
inventory::submit! { CommandSpace { command: "mail_gateway.mailboxes.index", space: SpaceOf::Instance } }

inventory::submit! {
    Command {
        bundle: KEY, name: "mail_gateway.poll", method: Method::Post, path: "/api/mail-gateway/poll", status: 200,
        description: "Reads every function mailbox now, as the job does each minute, and reports new, known, \
            refused and postponed mails. Needs mail_gateway.manage.",
        input_schema: || json!({ "type": "object", "additionalProperties": false }),
        run: poll_now,
    }
}
inventory::submit! { CommandSpace { command: "mail_gateway.poll", space: SpaceOf::Instance } }

inventory::submit! {
    Command {
        bundle: KEY, name: "mail_gateway.test_mail", method: Method::Post, path: "/api/mail-gateway/test-mail",
        status: 202,
        description: "Sends the German test mail to `to` through the outbox, to check the SMTP settings; the outbox \
            shows a failure. Needs mail_gateway.manage.",
        input_schema: || json!({
            "type": "object",
            "properties": { "to": { "type": "string", "format": "email", "maxLength": 254 } },
            "required": ["to"],
            "additionalProperties": false,
        }),
        run: test_mail,
    }
}
inventory::submit! { CommandSpace { command: "mail_gateway.test_mail", space: SpaceOf::Instance } }

inventory::submit! {
    Command {
        bundle: KEY, name: "mail_gateway.appointments.index", method: Method::Get,
        path: "/api/mail-gateway/appointments", status: 200,
        description: "The platform's appointments by start, 100 per page, from `from` (UTC time) on: subject, \
            times, room, attendees, cancelled, and whether the calendar of the function account is in step. Only \
            platform appointments; Exchange is never read. Needs mail_gateway.manage.",
        input_schema: || json!({
            "type": "object",
            "properties": {
                "from": { "type": "string", "pattern": "^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$" },
            },
            "additionalProperties": false,
        }),
        run: appointments_index,
    }
}
inventory::submit! { CommandSpace { command: "mail_gateway.appointments.index", space: SpaceOf::Instance } }

/// Appointments per page of `mail_gateway.appointments.index`.
pub const APPOINTMENTS_PAGE: u64 = 100;

/// A taken mail in the operator's list.
#[derive(Debug, Serialize)]
struct Listed {
    id: u64,
    mailbox: String,
    from: String,
    subject: String,
    received_at: String,
    automatic: Option<String>,
    attachments: usize,
}

#[derive(Deserialize)]
struct PageInput {
    before: Option<u64>,
}

fn messages_index(call: Call) -> CommandFuture {
    Box::pin(async move {
        require_manage(&call.user).await?;
        let input: PageInput = call.input()?;
        let below = input.before.unwrap_or(u64::MAX).min(i64::MAX.unsigned_abs());
        let rows = MailMessage::query()
            .filter(MailMessage::id.lt(below))
            .order_by(MailMessage::id.desc())
            .limit(PAGE)
            .get()
            .await?;
        let ids: Vec<u64> = rows.iter().map(|row| row.id).collect();
        let files = if ids.is_empty() {
            Vec::new()
        } else {
            MailAttachment::query()
                .filter(MailAttachment::message_id.is_in(ids))
                .get()
                .await?
        };
        let listed: Vec<Listed> = rows
            .into_iter()
            .map(|row| Listed {
                attachments: files.iter().filter(|file| file.message_id == row.id).count(),
                id: row.id,
                mailbox: row.mailbox,
                from: row.from_address,
                subject: row.subject,
                received_at: row.received_at,
                automatic: row.automatic,
            })
            .collect();
        to_json(listed)
    })
}

fn mailboxes_index(call: Call) -> CommandFuture {
    Box::pin(async move {
        require_manage(&call.user).await?;
        let rows = MailboxState::query()
            .order_by(MailboxState::address.asc())
            .get()
            .await?;
        let listed: Vec<Value> = rows
            .into_iter()
            .map(|row| {
                json!({
                    "address": row.address,
                    "received_until": row.received_until,
                    "last_polled_at": row.last_polled_at.map(|at| at.to_string()),
                    "last_error": row.last_error,
                })
            })
            .collect();
        to_json(listed)
    })
}

#[derive(Deserialize)]
struct FromInput {
    from: Option<String>,
}

fn appointments_index(call: Call) -> CommandFuture {
    Box::pin(async move {
        require_manage(&call.user).await?;
        let input: FromInput = call.input()?;
        let from = input.from.unwrap_or_default();
        if !from.is_empty() && !ulb_bundle_mail_gateway::ews::is_utc_time(&from) {
            return Err(laravel::abort_with(
                422,
                "`from` must be a UTC time like 2026-12-10T09:00:00Z",
            ));
        }
        let rows = MailAppointment::query()
            .filter(MailAppointment::starts_at.ge(from))
            .order_by(MailAppointment::starts_at.asc())
            .order_by(MailAppointment::id.asc())
            .limit(APPOINTMENTS_PAGE)
            .get()
            .await?;
        let listed: Vec<Value> = rows
            .iter()
            .map(|row| {
                let appointment = appointment_of(row);
                json!({
                    "key": row.key,
                    "subject": appointment.subject,
                    "start": appointment.start,
                    "end": appointment.end,
                    "location": appointment.location,
                    "attendees": appointment.attendees,
                    "cancelled": row.cancelled,
                    "in_step": row.synced_version >= row.version,
                    "last_error": row.last_error,
                })
            })
            .collect();
        to_json(listed)
    })
}

fn poll_now(call: Call) -> CommandFuture {
    Box::pin(async move {
        require_manage(&call.user).await?;
        to_json(poll().await?)
    })
}

#[derive(Deserialize)]
struct TestMailInput {
    to: String,
}

fn test_mail(call: Call) -> CommandFuture {
    Box::pin(async move {
        require_manage(&call.user).await?;
        let input: TestMailInput = call.input()?;
        let to = Address::parse(&input.to).map_err(|error| laravel::abort_with(422, error.to_string()))?;
        let sender = laravel::config().app.name.clone();
        let key = format!(
            "mail-gateway-test-{}-{}",
            call.user.id,
            laravel::now().timestamp().as_nanosecond()
        );
        let recorded = send_template(
            &key,
            "test_mail",
            vec![to],
            &[("requested_by", &call.user.name), ("sender", &sender)],
        )
        .await?;
        let entry = match recorded {
            Recorded::New(id) => Some(id),
            Recorded::Duplicate => None,
        };
        to_json(json!({ "outbox_entry": entry, "key": key }))
    })
}
