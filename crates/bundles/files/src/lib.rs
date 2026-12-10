//! Bundle `files` (#32, first slice #33; CHT-07, GRD-04): the rules for the
//! files of a space, free of the web framework (`okf/ops/bundles.md`).
//!
//! * A file lives in one space and in the platform's file store; this crate
//!   decides its name, its storage path, its order in the list, its origin
//!   badge and how its bytes travel over REST and MCP (base64).
//! * The glue in the application (`crate::bundles::files`) stores the rows,
//!   checks who may see the space and talks to the store behind its port.

use std::fmt::{self, Write as _};
use std::str::FromStr;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

/// The bundle's key.
pub const KEY: &str = "files";

/// Largest file in bytes [V]: 10 MiB, below Laravel's 16 MB limit for
/// multipart forms (the page's upload).
pub const MAX_BYTES: usize = 10 * 1024 * 1024;

/// Largest upload over REST and MCP [V]: 1 MiB. The bytes travel as base64
/// inside JSON, and Laravel reads at most 2 MB of JSON per request; larger
/// files go through the page until a streaming upload exists.
pub const MAX_API_BYTES: usize = 1024 * 1024;

/// Longest file name in bytes, the common limit of file systems.
pub const MAX_NAME_BYTES: usize = 255;

/// Where a file came from; the list shows it as a badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Origin {
    /// Uploaded straight into the space's file list.
    Upload,
    /// Attached to a work item.
    WorkItem,
    /// Attached to a wiki page.
    Wiki,
    /// Shared in a chat.
    Chat,
    /// Attached to a ticket.
    Ticket,
}

impl Origin {
    /// Every origin, in badge order.
    pub const ALL: [Self; 5] = [Self::Upload, Self::WorkItem, Self::Wiki, Self::Chat, Self::Ticket];

    /// The stored key: `upload`, `work-item`, `wiki`, `chat`, `ticket`.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Upload => "upload",
            Self::WorkItem => "work-item",
            Self::Wiki => "wiki",
            Self::Chat => "chat",
            Self::Ticket => "ticket",
        }
    }
}

impl fmt::Display for Origin {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.key())
    }
}

/// An origin key that is not one of [`Origin::ALL`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("`{0}` is not an origin (upload, work-item, wiki, chat or ticket)")]
pub struct UnknownOrigin(pub String);

impl FromStr for Origin {
    type Err = UnknownOrigin;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|origin| origin.key() == text)
            .ok_or_else(|| UnknownOrigin(text.to_owned()))
    }
}

/// Why a file is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FileError {
    /// The name is empty after trimming.
    #[error("the file name is empty")]
    EmptyName,
    /// The name is longer than [`MAX_NAME_BYTES`].
    #[error("the file name is longer than {MAX_NAME_BYTES} bytes")]
    LongName,
    /// The name holds `/`, `\` or a control character, or is `.` or `..`.
    #[error("the file name may not contain `/`, `\\` or control characters, nor be `.` or `..`")]
    BadName,
    /// The content is larger than [`MAX_BYTES`].
    #[error("the file is larger than {} MiB", MAX_BYTES / 1024 / 1024)]
    TooLarge,
    /// Base64 content over REST or MCP is larger than [`MAX_API_BYTES`].
    #[error("over REST and MCP a file may have at most {} MiB; upload larger files on the page", MAX_API_BYTES / 1024 / 1024)]
    TooLargeForApi,
    /// The content is not standard base64.
    #[error("the content is not base64")]
    NotBase64,
}

/// The name to store: trimmed, at most [`MAX_NAME_BYTES`], one path segment
/// without control characters. The store never sees it: its path comes from
/// [`storage_path`].
///
/// # Errors
///
/// [`FileError::EmptyName`], [`FileError::LongName`] or [`FileError::BadName`].
pub fn check_name(name: &str) -> Result<String, FileError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(FileError::EmptyName);
    }
    if name.len() > MAX_NAME_BYTES {
        return Err(FileError::LongName);
    }
    let separator = name
        .chars()
        .any(|character| matches!(character, '/' | '\\') || character.is_control());
    if separator || matches!(name, "." | "..") {
        return Err(FileError::BadName);
    }
    Ok(name.to_owned())
}

/// Refuses content larger than [`MAX_BYTES`].
///
/// # Errors
///
/// [`FileError::TooLarge`].
pub const fn check_size(size: usize) -> Result<(), FileError> {
    if size > MAX_BYTES {
        Err(FileError::TooLarge)
    } else {
        Ok(())
    }
}

/// The bytes of base64 `text` (standard alphabet, padded), as REST and MCP
/// carry an upload. Refuses text that would decode to more than
/// [`MAX_API_BYTES`] before decoding it.
///
/// # Errors
///
/// [`FileError::TooLargeForApi`] or [`FileError::NotBase64`].
pub fn decode(text: &str) -> Result<Vec<u8>, FileError> {
    let text = text.trim();
    // Four characters carry three bytes, less one per `=` of padding.
    let padding = text.bytes().rev().take_while(|byte| *byte == b'=').count();
    if (text.len() / 4 * 3).saturating_sub(padding) > MAX_API_BYTES {
        return Err(FileError::TooLargeForApi);
    }
    STANDARD.decode(text).map_err(|_| FileError::NotBase64)
}

/// `bytes` as standard, padded base64.
#[must_use]
pub fn encode(bytes: &[u8]) -> String {
    STANDARD.encode(bytes)
}

/// Where the store keeps the file `file_id` of space `space_id`. Built from
/// the numbers only, so a file name can never reach a path.
#[must_use]
pub fn storage_path(space_id: u64, file_id: u64) -> String {
    format!("spaces/{space_id}/{file_id}")
}

/// The content type of `bytes`, read from their first bytes, else
/// `application/octet-stream`. The name's extension is never trusted.
#[must_use]
pub fn content_type(bytes: &[u8]) -> &'static str {
    infer::get(bytes).map_or("application/octet-stream", |kind| kind.mime_type())
}

/// The `Content-Disposition` of a download: always `attachment`, so the
/// browser saves the file instead of showing it on the platform's origin.
/// An ASCII fallback name plus the UTF-8 name (RFC 6266, RFC 8187).
#[must_use]
pub fn disposition(name: &str) -> String {
    let fallback: String = name
        .chars()
        .map(|character| {
            if character == ' ' || (character.is_ascii_graphic() && !matches!(character, '"' | '\\' | '%')) {
                character
            } else {
                '_'
            }
        })
        .collect();
    let mut encoded = String::new();
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric() || b"!#$&+-.^_`|~".contains(&byte) {
            encoded.push(char::from(byte));
        } else {
            let _ = write!(encoded, "%{byte:02X}");
        }
    }
    format!("attachment; filename=\"{fallback}\"; filename*=UTF-8''{encoded}")
}

/// How the list is ordered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Sort {
    /// By name, ignoring case (default).
    #[default]
    Name,
    /// Newest upload first.
    Newest,
    /// Largest first.
    Largest,
}

impl Sort {
    /// Every order, as the list offers them.
    pub const ALL: [Self; 3] = [Self::Name, Self::Newest, Self::Largest];

    /// The key in the query string: `name`, `newest`, `largest`.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Newest => "newest",
            Self::Largest => "largest",
        }
    }

    /// The order named `key`; the default for anything else, so a bad
    /// query string still shows the list.
    #[must_use]
    pub fn parse(key: Option<&str>) -> Self {
        Self::ALL
            .into_iter()
            .find(|sort| Some(sort.key()) == key)
            .unwrap_or_default()
    }
}

/// What the order looks at in a listed file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SortFields<'a> {
    /// Its id; ties go by id, so the order is total.
    pub id: u64,
    /// Its name.
    pub name: &'a str,
    /// Bytes.
    pub size: u64,
    /// Upload time as RFC 3339 in UTC, which sorts as text.
    pub uploaded_at: &'a str,
}

/// Orders `files` by `sort`, ties by id (oldest first).
pub fn order<T>(files: &mut [T], sort: Sort, fields: impl Fn(&T) -> SortFields<'_>) {
    files.sort_by(|a, b| {
        let (a, b) = (fields(a), fields(b));
        let first = match sort {
            Sort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            Sort::Newest => b.uploaded_at.cmp(a.uploaded_at),
            Sort::Largest => b.size.cmp(&a.size),
        };
        first.then(a.id.cmp(&b.id))
    });
}

#[cfg(test)]
mod tests;
