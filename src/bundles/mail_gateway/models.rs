use laravel::model::model;
use laravel::time::Timestamp;

/// A mail taken from a function mailbox (#41, TKT-11). Address lists and
/// references are JSON arrays of text.
#[model(table = "mail_gateway_messages")]
pub struct MailMessage {
    pub id: u64,
    /// The function mailbox it arrived in.
    pub mailbox: String,
    /// `Message-ID` without brackets; unique per mailbox.
    pub message_id: String,
    pub from_address: String,
    pub from_name: Option<String>,
    pub reply_to: String,
    pub to_addresses: String,
    pub cc_addresses: String,
    pub subject: String,
    pub text_body: String,
    pub html_body: Option<String>,
    pub cut: bool,
    pub in_reply_to: Option<String>,
    pub references: String,
    pub sent_at: Option<i64>,
    /// Why a robot sent it; then nobody answers automatically.
    pub automatic: Option<String>,
    /// Exchange's `DateTimeReceived`.
    pub received_at: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// An attachment of a taken mail; the bytes are read on demand.
#[model(table = "mail_gateway_attachments")]
pub struct MailAttachment {
    pub id: u64,
    pub message_id: u64,
    pub position: i32,
    pub name: String,
    pub content_type: String,
    pub size: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// The read position of one function mailbox.
#[model(table = "mail_gateway_mailboxes")]
pub struct MailboxState {
    pub id: u64,
    pub address: String,
    /// The watermark: mails received at or after it are read next.
    pub received_until: String,
    pub last_polled_at: Option<Timestamp>,
    pub last_error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// An appointment of the platform (#42, SVC-05) and its copy in the
/// calendar of the function account. The platform's row is the source;
/// Exchange follows it.
#[model(table = "mail_gateway_appointments")]
pub struct MailAppointment {
    pub id: u64,
    /// The caller's key, such as `cadences:meeting:12`; unique.
    pub key: String,
    pub subject: String,
    pub text_body: String,
    /// UTC, `YYYY-MM-DDTHH:MM:SSZ`.
    pub starts_at: String,
    pub ends_at: String,
    pub location: Option<String>,
    /// JSON array of addresses.
    pub attendees: String,
    pub cancelled: bool,
    /// Counts the changes; the outbox key carries it.
    pub version: i64,
    /// The version Exchange has.
    pub synced_version: i64,
    /// The EWS item ID once Exchange has the item.
    pub item_id: Option<String>,
    /// The function account whose calendar holds the item.
    pub mailbox: Option<String>,
    pub last_error: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
