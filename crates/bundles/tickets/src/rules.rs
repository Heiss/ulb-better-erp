//! The tickets' pure rules (TKT-01 to TKT-04): subject and text of a
//! request, the name of a desk, the ticket ID, the ticket tag in a mail
//! subject (threading by reference) and who sees which author. No
//! framework, no database; the commands call these.

use serde::Serialize;

/// Prefix of a ticket's artifact ID: `TK-17`.
pub const PREFIX: &str = "TK";

/// Most characters of a subject, as a mail client shows it in one line.
pub const MAX_SUBJECT_CHARS: usize = 200;

/// Most characters of one entry; a mail body longer than this is cut by the
/// mail intake, not refused.
pub const MAX_BODY_CHARS: usize = 20_000;

/// Most characters of a desk's name, as requesters see it.
pub const MAX_DESK_NAME_CHARS: usize = 80;

/// Tickets per page when the caller names none.
pub const DEFAULT_PAGE: usize = 50;

/// Most tickets per page.
pub const MAX_PAGE: usize = 200;

/// Why a request, an entry or a desk name is refused; the text is what the
/// caller reads (German, as every text a person sees).
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TicketError {
    /// The subject is only white space.
    #[error("Der Betreff ist leer.")]
    EmptySubject,
    /// More than [`MAX_SUBJECT_CHARS`] characters.
    #[error("Der Betreff hat {0} Zeichen, höchstens {MAX_SUBJECT_CHARS} sind erlaubt.")]
    SubjectTooLong(usize),
    /// The text is only white space.
    #[error("Der Text ist leer.")]
    EmptyBody,
    /// More than [`MAX_BODY_CHARS`] characters.
    #[error("Der Text hat {0} Zeichen, höchstens {MAX_BODY_CHARS} sind erlaubt.")]
    BodyTooLong(usize),
    /// The desk name is only white space.
    #[error("Der Name der Anlaufstelle ist leer.")]
    EmptyDeskName,
    /// More than [`MAX_DESK_NAME_CHARS`] characters.
    #[error("Der Name der Anlaufstelle hat {0} Zeichen, höchstens {MAX_DESK_NAME_CHARS} sind erlaubt.")]
    DeskNameTooLong(usize),
}

/// `text` trimmed if it is not empty and has at most `max` characters
/// (Unicode scalar values); `Err(Some(n))` when too long, `Err(None)` when
/// empty.
fn bounded(text: &str, max: usize) -> Result<String, Option<usize>> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Err(None);
    }
    let chars = trimmed.chars().count();
    if chars > max {
        return Err(Some(chars));
    }
    Ok(trimmed.to_owned())
}

/// The subject as it is stored: one line, trimmed, not empty, at most
/// [`MAX_SUBJECT_CHARS`] characters. Line breaks (a folded mail header)
/// become single spaces.
///
/// # Errors
///
/// [`TicketError::EmptySubject`] or [`TicketError::SubjectTooLong`].
pub fn check_subject(subject: &str) -> Result<String, TicketError> {
    let one_line = subject.split_whitespace().collect::<Vec<_>>().join(" ");
    bounded(&one_line, MAX_SUBJECT_CHARS)
        .map_err(|error| error.map_or(TicketError::EmptySubject, TicketError::SubjectTooLong))
}

/// The text of an entry as it is stored: trimmed, not empty, at most
/// [`MAX_BODY_CHARS`] characters.
///
/// # Errors
///
/// [`TicketError::EmptyBody`] or [`TicketError::BodyTooLong`].
pub fn check_body(body: &str) -> Result<String, TicketError> {
    bounded(body, MAX_BODY_CHARS).map_err(|error| error.map_or(TicketError::EmptyBody, TicketError::BodyTooLong))
}

/// The name of a desk as it is stored: one line, trimmed, not empty, at
/// most [`MAX_DESK_NAME_CHARS`] characters.
///
/// # Errors
///
/// [`TicketError::EmptyDeskName`] or [`TicketError::DeskNameTooLong`].
pub fn check_desk_name(name: &str) -> Result<String, TicketError> {
    let one_line = name.split_whitespace().collect::<Vec<_>>().join(" ");
    bounded(&one_line, MAX_DESK_NAME_CHARS)
        .map_err(|error| error.map_or(TicketError::EmptyDeskName, TicketError::DeskNameTooLong))
}

/// The page size the caller asked for, within `1..=MAX_PAGE`.
#[must_use]
pub fn page_size(asked: Option<usize>) -> usize {
    asked.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE)
}

/// The artifact ID of ticket `number`: `TK-17`.
#[must_use]
pub fn ticket_id(number: u64) -> String {
    format!("{PREFIX}-{number}")
}

/// The subject of a mail about ticket `number`: the tag `[TK-17]` in front,
/// once, so a reply finds its ticket ([`tagged_ticket`]).
#[must_use]
pub fn tagged_subject(number: u64, subject: &str) -> String {
    let tag = format!("[{}]", ticket_id(number));
    if subject.contains(&tag) {
        subject.to_owned()
    } else {
        format!("{tag} {subject}")
    }
}

/// The ticket a mail subject names by its tag `[TK-17]`, the first one if
/// several; `None` without a valid tag. Threading by reference (#49): a
/// reply keeps the tag, a new mail has none and opens a ticket.
#[must_use]
pub fn tagged_ticket(subject: &str) -> Option<u64> {
    let open = format!("[{PREFIX}-");
    let mut rest = subject;
    while let Some(start) = rest.find(&open) {
        let after = &rest[start + open.len()..];
        let digits: &str = after.split(']').next().unwrap_or_default();
        let closed = after.len() > digits.len();
        let valid = closed
            && (1..=ulb_core::reference::MAX_DIGITS).contains(&digits.len())
            && !digits.starts_with('0')
            && digits.bytes().all(|byte| byte.is_ascii_digit());
        if valid {
            return digits.parse().ok();
        }
        rest = after;
    }
    None
}

/// Who wrote an entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    /// The requester (the request itself and their later answers).
    Requester,
    /// A member of the service team.
    Team,
}

impl Side {
    /// The stored value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Requester => "requester",
            Self::Team => "team",
        }
    }

    /// The side of a stored value; unknown values count as the team's, so
    /// a corrupt row never shows a team member as the requester.
    #[must_use]
    pub fn parse(value: &str) -> Self {
        if value == "requester" {
            Self::Requester
        } else {
            Self::Team
        }
    }
}

/// One entry of a ticket as a reader sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Entry {
    /// Increasing id: a later entry has a larger id.
    pub id: u64,
    /// Who wrote it.
    pub side: Side,
    /// The author's account; `None` when hidden ([`hide_team_authors`]) or
    /// for a requester known only by mail address.
    pub author_id: Option<u64>,
    /// The author's display name; `None` like `author_id`.
    pub author: Option<String>,
    /// The text.
    pub body: String,
    /// An internal note of the team (#50), never the requester's to read.
    pub internal: bool,
    /// When it was written (RFC 3339).
    pub at: String,
}

/// RCH-02: a reader who may not see the persons of the space's team reads
/// team entries without their author (the requester sees "Serviceteam").
/// The reader's own entries and the requester's entries keep their author.
pub fn hide_team_authors<'a>(entries: impl IntoIterator<Item = &'a mut Entry>, reader_id: u64, sees_persons: bool) {
    if sees_persons {
        return;
    }
    for entry in entries {
        if entry.side == Side::Team && entry.author_id != Some(reader_id) {
            entry.author_id = None;
            entry.author = None;
        }
    }
}

#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
