//! Text blocks of a service team (#50, TKT-05): prepared answers with
//! placeholders such as `{{ticket}}`, filled in for one ticket. No
//! framework, no database.

use crate::rules::MAX_BODY_CHARS;

/// Most characters of a text block's title.
pub const MAX_TITLE_CHARS: usize = 80;

/// Most text blocks of one space, so a list stays one page.
pub const MAX_PER_SPACE: usize = 200;

/// A placeholder and what it is replaced with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Placeholder {
    /// The ticket's ID, `TK-17`.
    Ticket,
    /// The ticket's subject.
    Subject,
    /// The requester's name, else their mail address.
    Requester,
    /// The name of the space's desk.
    Desk,
}

impl Placeholder {
    /// Every placeholder. The writer's own name is not one: team authors
    /// stay hidden from the requester (RCH-02) unless they write it out.
    pub const ALL: [Self; 4] = [Self::Ticket, Self::Subject, Self::Requester, Self::Desk];

    /// The name between the braces.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Ticket => "ticket",
            Self::Subject => "subject",
            Self::Requester => "requester",
            Self::Desk => "desk",
        }
    }

    fn of(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|placeholder| placeholder.name() == name)
    }
}

/// The placeholders as they are written, for the pages and the schema.
#[must_use]
pub fn placeholders() -> Vec<String> {
    Placeholder::ALL
        .iter()
        .map(|placeholder| format!("{{{{{}}}}}", placeholder.name()))
        .collect()
}

/// What the placeholders of one ticket stand for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Values {
    /// `TK-17`.
    pub ticket: String,
    /// The subject.
    pub subject: String,
    /// Name or mail address of the requester.
    pub requester: String,
    /// The desk's name.
    pub desk: String,
}

impl Values {
    fn get(&self, placeholder: Placeholder) -> &str {
        match placeholder {
            Placeholder::Ticket => &self.ticket,
            Placeholder::Subject => &self.subject,
            Placeholder::Requester => &self.requester,
            Placeholder::Desk => &self.desk,
        }
    }
}

/// Why a text block is refused; the text is what the caller reads.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TextBlockError {
    /// The title is only white space.
    #[error("Der Titel ist leer.")]
    EmptyTitle,
    /// More than [`MAX_TITLE_CHARS`] characters.
    #[error("Der Titel hat {0} Zeichen, höchstens {MAX_TITLE_CHARS} sind erlaubt.")]
    TitleTooLong(usize),
    /// The text is only white space.
    #[error("Der Text ist leer.")]
    EmptyBody,
    /// More than [`MAX_BODY_CHARS`] characters.
    #[error("Der Text hat {0} Zeichen, höchstens {MAX_BODY_CHARS} sind erlaubt.")]
    BodyTooLong(usize),
    /// `{{name}}` with a name that is no placeholder.
    #[error("Den Platzhalter {{{{{0}}}}} gibt es nicht.")]
    UnknownPlaceholder(String),
    /// `{{` without `}}`.
    #[error("Ein Platzhalter ist nicht geschlossen.")]
    Unclosed,
}

/// One piece of a template.
enum Piece<'a> {
    Text(&'a str),
    Slot(Placeholder),
}

/// The template in pieces.
fn pieces(template: &str) -> Result<Vec<Piece<'_>>, TextBlockError> {
    let mut pieces = Vec::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        pieces.push(Piece::Text(&rest[..start]));
        let after = &rest[start + 2..];
        let end = after.find("}}").ok_or(TextBlockError::Unclosed)?;
        let name = after[..end].trim();
        let placeholder = Placeholder::of(name).ok_or_else(|| TextBlockError::UnknownPlaceholder(name.to_owned()))?;
        pieces.push(Piece::Slot(placeholder));
        rest = &after[end + 2..];
    }
    pieces.push(Piece::Text(rest));
    Ok(pieces)
}

/// The title as it is stored: one line, trimmed, not empty, at most
/// [`MAX_TITLE_CHARS`] characters.
///
/// # Errors
///
/// [`TextBlockError::EmptyTitle`] or [`TextBlockError::TitleTooLong`].
pub fn check_title(title: &str) -> Result<String, TextBlockError> {
    let one_line = title.split_whitespace().collect::<Vec<_>>().join(" ");
    let chars = one_line.chars().count();
    if chars == 0 {
        return Err(TextBlockError::EmptyTitle);
    }
    if chars > MAX_TITLE_CHARS {
        return Err(TextBlockError::TitleTooLong(chars));
    }
    Ok(one_line)
}

/// The template as it is stored: trimmed, not empty, at most
/// [`MAX_BODY_CHARS`] characters, every `{{…}}` a known placeholder.
///
/// # Errors
///
/// [`TextBlockError::EmptyBody`], [`TextBlockError::BodyTooLong`],
/// [`TextBlockError::UnknownPlaceholder`] or [`TextBlockError::Unclosed`].
pub fn check_template(template: &str) -> Result<String, TextBlockError> {
    let trimmed = template.trim();
    let chars = trimmed.chars().count();
    if chars == 0 {
        return Err(TextBlockError::EmptyBody);
    }
    if chars > MAX_BODY_CHARS {
        return Err(TextBlockError::BodyTooLong(chars));
    }
    pieces(trimmed)?;
    Ok(trimmed.to_owned())
}

/// The template filled in with `values`, cut to [`MAX_BODY_CHARS`]
/// characters so it fits an entry. A stored template that no longer
/// parses is returned as it is.
#[must_use]
pub fn render(template: &str, values: &Values) -> String {
    let Ok(pieces) = pieces(template) else {
        return template.to_owned();
    };
    let text: String = pieces
        .into_iter()
        .map(|piece| match piece {
            Piece::Text(text) => text,
            Piece::Slot(placeholder) => values.get(placeholder),
        })
        .collect();
    text.chars().take(MAX_BODY_CHARS).collect()
}

#[cfg(test)]
#[path = "text_blocks_tests.rs"]
mod tests;
