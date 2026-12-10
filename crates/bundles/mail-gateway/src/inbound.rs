//! A mail that arrived in a function mailbox (TKT-11): parsed from its MIME
//! source, checked against the limits, and marked when a robot sent it, so
//! that no subscriber answers it automatically (mail loops with
//! autoresponders, bounces and lists; RFC 3834 section 2).

use mail_parser::{Headers, MessageParser, MessagePart};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::address::{Address, clean_name};
use crate::outgoing::{MAX_MESSAGE_ID, is_message_id};

/// Limits of one incoming mail.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Largest MIME source in bytes; a larger mail is refused.
    pub max_bytes: usize,
    /// Most attachments; a mail with more is refused.
    pub max_attachments: usize,
    /// Longest text or HTML body kept, in bytes; longer ones are cut.
    pub max_body: usize,
}

impl Limits {
    /// 25 MiB per mail (Exchange's default receive limit is in that range),
    /// 20 attachments, 256 KiB of text and of HTML.
    pub const DEFAULT: Self = Self {
        max_bytes: 25 * 1024 * 1024,
        max_attachments: 20,
        max_body: 256 * 1024,
    };
}

/// Why an incoming mail is not taken.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum InboundError {
    #[error("the mail has {0} bytes, more than the limit")]
    TooLarge(usize),
    #[error("the data is not a mail")]
    NotAMail,
    #[error("the mail has no sender address that can be answered")]
    NoSender,
    #[error("the mail has {0} attachments, more than the limit")]
    TooManyAttachments(usize),
}

/// One attachment.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Attachment {
    /// File name without path, at most 255 characters.
    pub name: String,
    /// MIME type, such as `application/pdf`.
    pub content_type: String,
    /// The decoded bytes.
    #[serde(skip)]
    pub content: Vec<u8>,
}

/// An incoming mail as subscribers (tickets) get it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InboundMail {
    /// The `Message-ID` without brackets; for a mail without one, a stable
    /// ID from the hash of its source.
    pub message_id: String,
    pub from: Address,
    pub from_name: Option<String>,
    /// Where an answer goes: `Reply-To`, else the sender.
    pub reply_to: Address,
    pub to: Vec<Address>,
    pub cc: Vec<Address>,
    /// Subject, one line, may be empty.
    pub subject: String,
    /// Plain text (converted from HTML when the mail has only HTML).
    pub text: String,
    /// The HTML body, if any; never shown unsanitised.
    pub html: Option<String>,
    /// Whether text or HTML was cut to the limit.
    pub cut: bool,
    pub in_reply_to: Option<String>,
    pub references: Vec<String>,
    /// The `Date` header as Unix seconds.
    pub sent_at: Option<i64>,
    /// Why a robot sent it (then nobody answers automatically).
    pub automatic: Option<String>,
    pub attachments: Vec<Attachment>,
}

fn header_text(headers: &Headers<'_>, name: &str) -> Option<String> {
    headers.get(name).map(|header| {
        String::from_utf8_lossy(header.raw_value())
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    })
}

/// Why a robot sent the mail with these headers and this sender, `None`
/// for a person's mail. `own` are the platform's own addresses: a mail
/// from one of them is the platform's own mail come back.
#[must_use]
pub fn automatic_reason(headers: &Headers<'_>, from: Option<&Address>, own: &[Address]) -> Option<String> {
    if let Some(value) = header_text(headers, "Auto-Submitted")
        && !value.eq_ignore_ascii_case("no")
    {
        return Some(format!("Auto-Submitted: {value}"));
    }
    if let Some(value) = header_text(headers, "Precedence")
        && ["bulk", "junk", "list"]
            .iter()
            .any(|kind| value.eq_ignore_ascii_case(kind))
    {
        return Some(format!("Precedence: {value}"));
    }
    if headers.contains("List-Id") {
        return Some("List-Id: mailing list".to_owned());
    }
    if header_text(headers, "Return-Path").is_some_and(|value| value.replace(' ', "") == "<>") {
        return Some("Return-Path: <> (bounce)".to_owned());
    }
    if let Some(value) = header_text(headers, "X-Auto-Response-Suppress")
        && ["all", "oof", "autoreply"]
            .iter()
            .any(|kind| value.to_ascii_lowercase().contains(kind))
    {
        return Some(format!("X-Auto-Response-Suppress: {value}"));
    }
    match from {
        Some(from) if own.iter().any(|address| address.same_mailbox(from)) => {
            Some(format!("sent by the platform's own address {from}"))
        }
        _ => None,
    }
}

fn addresses(list: Option<mail_parser::AddressList<'_>>) -> Vec<Address> {
    list.map(|list| {
        list.mailboxes()
            .filter_map(|mailbox| mailbox.address().and_then(|text| Address::parse(text).ok()))
            .collect()
    })
    .unwrap_or_default()
}

fn ids(list: Option<mail_parser::TextList<'_>>) -> Vec<String> {
    list.map(|list| list.iter().filter(|id| is_message_id(id)).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// `text` cut to at most `max` bytes at a character boundary, and whether it was cut.
#[must_use]
pub fn cut(text: &str, max: usize) -> (String, bool) {
    if text.len() <= max {
        return (text.to_owned(), false);
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    (text[..end].to_owned(), true)
}

/// A file name as it may be stored: the last path segment, control
/// characters removed, at most 255 characters; `fallback` when empty.
#[must_use]
pub fn clean_file_name(name: Option<&str>, fallback: &str) -> String {
    let last = name.unwrap_or_default().rsplit(['/', '\\']).next().unwrap_or_default();
    let cleaned: String = last.chars().filter(|c| !c.is_control()).take(255).collect();
    let cleaned = cleaned.trim();
    if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
        fallback.to_owned()
    } else {
        cleaned.to_owned()
    }
}

fn attachment(index: usize, part: &MessagePart<'_>) -> Attachment {
    let content_type = part.content_type().map_or_else(
        || "application/octet-stream".to_owned(),
        |kind| match kind.subtype() {
            Some(sub) => format!("{}/{sub}", kind.ctype()).to_ascii_lowercase(),
            None => kind.ctype().to_ascii_lowercase(),
        },
    );
    let fallback = if part.is_message() {
        format!("nachricht-{}.eml", index + 1)
    } else {
        format!("anhang-{}", index + 1)
    };
    Attachment {
        name: clean_file_name(part.attachment_name(), &fallback),
        content_type,
        content: part.decoded().into_owned(),
    }
}

fn stable_id(raw: &[u8]) -> String {
    let hash = Sha256::digest(raw);
    let hex = crate::outgoing::hex(&hash[..16]);
    format!("sha256-{hex}@no-message-id.invalid")
}

fn bodies(message: &mail_parser::Message<'_>, limits: &Limits) -> (String, Option<String>, bool) {
    let text = message
        .body_text(0)
        .map(std::borrow::Cow::into_owned)
        .unwrap_or_default();
    let has_html = message.html_body().any(|part| part.is_content_type("text", "html"));
    let html = has_html
        .then(|| message.body_html(0).map(std::borrow::Cow::into_owned))
        .flatten();
    let (text, text_cut) = cut(&text, limits.max_body);
    let (html, html_cut) = match html {
        Some(html) => {
            let (html, was_cut) = cut(&html, limits.max_body);
            (Some(html), was_cut)
        }
        None => (None, false),
    };
    (text, html, text_cut || html_cut)
}

/// Parses the MIME source `raw` of a mail. `own` are the platform's own
/// addresses (sender and function mailboxes), see [`automatic_reason`].
///
/// # Errors
///
/// An [`InboundError`] when the mail is too large, not a mail, has no
/// sender address or too many attachments.
pub fn parse(raw: &[u8], limits: &Limits, own: &[Address]) -> Result<InboundMail, InboundError> {
    if raw.len() > limits.max_bytes {
        return Err(InboundError::TooLarge(raw.len()));
    }
    let message = MessageParser::default().parse(raw).ok_or(InboundError::NotAMail)?;
    if message.headers().is_empty() {
        return Err(InboundError::NotAMail);
    }
    let sender = message.from().and_then(|from| from.first());
    let from = sender
        .and_then(|mailbox| mailbox.address())
        .and_then(|text| Address::parse(text).ok())
        .ok_or(InboundError::NoSender)?;
    let count = message.attachments().len();
    if count > limits.max_attachments {
        return Err(InboundError::TooManyAttachments(count));
    }
    let (text, html, was_cut) = bodies(&message, limits);
    let message_id = message
        .message_id()
        .filter(|id| is_message_id(id) && id.len() <= MAX_MESSAGE_ID)
        .map_or_else(|| stable_id(raw), str::to_owned);
    Ok(InboundMail {
        automatic: automatic_reason(&message.headers(), Some(&from), own),
        message_id,
        from_name: sender.and_then(|mailbox| mailbox.name()).and_then(clean_name),
        reply_to: addresses(message.reply_to())
            .into_iter()
            .next()
            .unwrap_or_else(|| from.clone()),
        from,
        to: addresses(message.to()),
        cc: addresses(message.cc()),
        subject: clean_subject(message.subject().unwrap_or_default()),
        text,
        html,
        cut: was_cut,
        in_reply_to: ids(message.in_reply_to()).into_iter().next(),
        references: ids(message.references()),
        sent_at: message
            .date()
            .filter(mail_parser::DateTime::is_valid)
            .map(|date| date.to_timestamp()),
        attachments: message
            .attachments()
            .enumerate()
            .map(|(index, part)| attachment(index, &part))
            .collect(),
    })
}

/// A subject on one line: control characters become spaces, white space
/// runs one space, at most 998 characters (RFC 5322 line length).
#[must_use]
pub fn clean_subject(subject: &str) -> String {
    let spaced: String = subject.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    spaced
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(998)
        .collect()
}

#[cfg(test)]
#[path = "inbound_tests.rs"]
mod tests;
