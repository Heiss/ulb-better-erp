//! A mail the platform sends (KAD-08, TKT-06): what a part records in the
//! outbox (kind `mail.send`) and what the SMTP handler checks again before
//! it sends. Every mail of the platform is machine-made, so it carries
//! `Auto-Submitted` (RFC 3834) and other robots do not answer it; a reply
//! to an incoming mail says `auto-replied`, so a requester's autoresponder
//! and the platform never write to each other in a loop.

use serde::{Deserialize, Serialize};
use ulb_core::outbox::Outcome;

use crate::address::Address;

/// Most addressees (To and Cc together) of one mail.
pub const MAX_RECIPIENTS: usize = 50;
/// Longest subject in characters.
pub const MAX_SUBJECT: usize = 255;
/// Largest text body in bytes.
pub const MAX_TEXT: usize = 256 * 1024;
/// Longest message ID in bytes (without the angle brackets).
pub const MAX_MESSAGE_ID: usize = 250;

/// Why a mail is not sent.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum MailError {
    #[error("a mail needs at least one addressee")]
    NoRecipient,
    #[error("a mail has at most {MAX_RECIPIENTS} addressees")]
    TooManyRecipients,
    #[error("the subject must be 1 to {MAX_SUBJECT} characters without line breaks")]
    Subject,
    #[error("the text must be at most {MAX_TEXT} bytes without NUL characters")]
    Text,
    #[error("`{0}` is not a message ID")]
    MessageId(String),
}

/// What kind of robot mail it is (`Auto-Submitted`, RFC 3834).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Auto {
    /// Made by the platform on its own (a notification).
    #[default]
    Generated,
    /// Made in answer to an incoming mail (a receipt).
    Replied,
}

impl Auto {
    /// The header value.
    #[must_use]
    pub fn header(self) -> &'static str {
        match self {
            Self::Generated => "auto-generated",
            Self::Replied => "auto-replied",
        }
    }
}

/// A mail to send; the outbox payload of kind `mail.send`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutgoingMail {
    pub to: Vec<Address>,
    #[serde(default)]
    pub cc: Vec<Address>,
    /// Where answers go, such as the function mailbox of the tickets.
    #[serde(default)]
    pub reply_to: Option<Address>,
    pub subject: String,
    /// Plain text body.
    pub text: String,
    /// Message ID (without brackets) of the mail this one answers.
    #[serde(default)]
    pub in_reply_to: Option<String>,
    /// Message IDs (without brackets) of the thread, oldest first.
    #[serde(default)]
    pub references: Vec<String>,
    #[serde(default)]
    pub auto: Auto,
}

/// Whether `id` is a message ID as the platform writes and accepts it:
/// `left@right`, printable ASCII without white space, brackets or quotes.
#[must_use]
pub fn is_message_id(id: &str) -> bool {
    let printable = id
        .chars()
        .all(|c| c.is_ascii_graphic() && !matches!(c, '<' | '>' | '"' | '\\' | '(' | ')' | ',' | ';' | '[' | ']'));
    let parts = id.split_once('@');
    printable
        && id.len() <= MAX_MESSAGE_ID
        && parts.is_some_and(|(left, right)| !left.is_empty() && !right.is_empty() && !right.contains('@'))
}

impl OutgoingMail {
    /// Checks the mail.
    ///
    /// # Errors
    ///
    /// The first [`MailError`] found.
    pub fn check(&self) -> Result<(), MailError> {
        if self.to.is_empty() {
            return Err(MailError::NoRecipient);
        }
        if self.to.len() + self.cc.len() > MAX_RECIPIENTS {
            return Err(MailError::TooManyRecipients);
        }
        let subject_chars = self.subject.chars().count();
        if self.subject.trim().is_empty() || subject_chars > MAX_SUBJECT || self.subject.chars().any(char::is_control) {
            return Err(MailError::Subject);
        }
        if self.text.len() > MAX_TEXT || self.text.contains('\0') {
            return Err(MailError::Text);
        }
        for id in self.in_reply_to.iter().chain(&self.references) {
            if !is_message_id(id) {
                return Err(MailError::MessageId(id.chars().take(MAX_MESSAGE_ID).collect()));
            }
        }
        Ok(())
    }
}

/// The message ID of the mail recorded under the outbox key `key`, without
/// brackets: the same key always gives the same ID, so a receiver that got
/// the mail already recognises a repeated delivery (outbox idempotency). A
/// key that is no dot-atom is written as hex behind `k`.
#[must_use]
pub fn message_id(key: &str, domain: &str) -> String {
    let safe = !key.is_empty()
        && key
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
    let left = if safe {
        key.to_owned()
    } else {
        format!("k{}", hex(key.as_bytes()))
    };
    format!("{left}@{domain}")
}

/// Lower-case hex of `bytes`.
#[must_use]
pub fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|byte| [DIGITS[usize::from(byte >> 4)], DIGITS[usize::from(byte & 0xf)]])
        .map(char::from)
        .collect()
}

/// What the outbox does after an SMTP failure: a reply code `4xx`, or no
/// code at all (connection, TLS, timeout), is temporary; `5xx` is final
/// (unknown mailbox, refused sender, failed login) until the operator
/// retries.
#[must_use]
pub fn after_smtp_error(code: Option<u16>, message: &str) -> Outcome {
    let text = match code {
        Some(code) => format!("SMTP {code}: {message}"),
        None => format!("SMTP: {message}"),
    };
    match code {
        Some(500..=599) => Outcome::Reject(text),
        _ => Outcome::Retry(text),
    }
}

#[cfg(test)]
#[path = "outgoing_tests.rs"]
mod tests;
