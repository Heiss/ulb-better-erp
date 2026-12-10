//! Typed references between artifacts (#11, WI-03, UX-05;
//! `okf/architecture/references.md`).
//!
//! Every artifact has an ID of its type's prefix and a number, such as
//! `WI-405`. A bundle registers its artifact type with a prefix, a class
//! and a resolver; the application turns every ID in a text into a badge
//! and stores links between any two artifacts. This module holds the pure
//! rules: the ID syntax, finding IDs in text, the checks of the registered
//! types and the order of a link's two ends.
//!
//! The browser finds IDs with the same rule (`resources/js/references/ids.ts`);
//! both sides run the cases in `reference_cases.json`.

use std::fmt;
use std::str::FromStr;

use crate::class::{InformationClass, Zone};

/// Most digits of an ID's number: 15 keeps every number exact in a
/// JavaScript `Number` (below 2^53).
pub const MAX_DIGITS: usize = 15;

/// Most IDs one request may resolve, so a text cannot fan out into an
/// unbounded number of lookups.
pub const MAX_RESOLVE: usize = 50;

/// Most characters of an ID: a prefix of 6, the dash, 15 digits.
pub const MAX_ID_LEN: usize = 6 + 1 + MAX_DIGITS;

/// The typed ID of one artifact: a prefix of its type and a number.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RefId {
    prefix: String,
    number: u64,
}

/// Why a text or a pair of IDs is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RefError {
    /// The text is not `PREFIX-NUMBER`.
    #[error("`{0}` is not an artifact ID like `WI-405`")]
    Malformed(String),
    /// A link needs two different artifacts.
    #[error("an artifact cannot be linked to itself")]
    SelfLink,
    /// A request names more than [`MAX_RESOLVE`] distinct IDs.
    #[error("at most {MAX_RESOLVE} distinct IDs per request")]
    TooMany,
}

/// Whether `prefix` is a valid type prefix: 2 to 6 characters, an upper-case
/// ASCII letter first, then upper-case ASCII letters or digits.
#[must_use]
pub fn prefix_is_valid(prefix: &str) -> bool {
    let bytes = prefix.as_bytes();
    (2..=6).contains(&bytes.len())
        && bytes[0].is_ascii_uppercase()
        && bytes
            .iter()
            .all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
}

fn number_is_valid(digits: &str) -> bool {
    (1..=MAX_DIGITS).contains(&digits.len())
        && !digits.starts_with('0')
        && digits.bytes().all(|byte| byte.is_ascii_digit())
}

impl RefId {
    /// The ID `prefix-number`.
    ///
    /// # Errors
    ///
    /// [`RefError::Malformed`] for an invalid prefix, the number 0 or a
    /// number of more than [`MAX_DIGITS`] digits.
    pub fn new(prefix: &str, number: u64) -> Result<Self, RefError> {
        format!("{prefix}-{number}").parse()
    }

    /// The type prefix, such as `WI`.
    #[must_use]
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// The number within the type.
    #[must_use]
    pub const fn number(&self) -> u64 {
        self.number
    }
}

impl fmt::Display for RefId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}-{}", self.prefix, self.number)
    }
}

impl FromStr for RefId {
    type Err = RefError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let malformed = || RefError::Malformed(text.to_owned());
        let (prefix, digits) = text.split_once('-').ok_or_else(malformed)?;
        if !prefix_is_valid(prefix) || !number_is_valid(digits) {
            return Err(malformed());
        }
        let number = digits.parse().map_err(|_| malformed())?;
        Ok(Self {
            prefix: prefix.to_owned(),
            number,
        })
    }
}

/// An ID found in a text, with its byte range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    /// Byte offset of the first character.
    pub start: usize,
    /// Byte offset after the last character.
    pub end: usize,
    /// The ID.
    pub id: RefId,
}

/// A character that glues to an ID, so `abcWI-4`, `WI-4-2` and `WI-4_x`
/// contain no ID.
fn is_word(character: char) -> bool {
    character.is_alphanumeric() || character == '-' || character == '_'
}

/// Every ID in `text`, in order. An ID stands alone: the characters before
/// and after it are not letters, digits, `-` or `_`. Whether an ID names an
/// artifact the reader may see is the resolver's question, not this one's.
#[must_use]
pub fn scan(text: &str) -> Vec<Found> {
    let mut found = Vec::new();
    let mut word_start = None;
    // One pass over the characters, closed by a non-word end marker: no index
    // arithmetic, so the loop always ends.
    let characters = text
        .char_indices()
        .map(|(index, character)| (index, is_word(character)));
    for (index, word) in characters.chain(std::iter::once((text.len(), false))) {
        match (word_start, word) {
            (None, true) => word_start = Some(index),
            (Some(start), false) => {
                word_start = None;
                if let Ok(id) = text[start..index].parse() {
                    found.push(Found { start, end: index, id });
                }
            }
            _ => {}
        }
    }
    found
}

/// The distinct IDs of `text`, in order of first appearance.
///
/// # Errors
///
/// [`RefError::TooMany`] for more than [`MAX_RESOLVE`] distinct IDs, so a
/// text cannot fan out into an unbounded number of lookups.
pub fn distinct_ids(text: &str) -> Result<Vec<RefId>, RefError> {
    let mut ids: Vec<RefId> = Vec::new();
    for found in scan(text) {
        if !ids.contains(&found.id) {
            if ids.len() == MAX_RESOLVE {
                return Err(RefError::TooMany);
            }
            ids.push(found.id);
        }
    }
    Ok(ids)
}

/// A registered artifact type as the checks see it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TypeSpec {
    /// Prefix of its IDs.
    pub prefix: String,
    /// Bundle that registers it, or `"core"`.
    pub bundle: String,
    /// The highest class an artifact of this type can have.
    pub class: InformationClass,
}

/// Why the registered artifact types cannot start.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TypeError {
    /// The prefix breaks the rule of [`prefix_is_valid`].
    #[error("artifact prefix `{0}` must be 2 to 6 characters of A-Z or 0-9, a letter first")]
    InvalidPrefix(String),
    /// Two types share one prefix.
    #[error("artifact prefix `{0}` is registered twice")]
    DuplicatePrefix(String),
    /// The type's bundle is not registered.
    #[error("artifact prefix `{prefix}` belongs to the unknown bundle `{bundle}`")]
    UnknownBundle {
        /// The prefix.
        prefix: String,
        /// The bundle it names.
        bundle: String,
    },
    /// The zone does not admit the type's class: a V3 type in zone N, or V4
    /// anywhere (abuse case Z2 in `okf/architecture/zones.md`).
    #[error("artifact prefix `{prefix}` is {class}, which zone {zone} does not admit")]
    Refused {
        /// The prefix.
        prefix: String,
        /// The type's class.
        class: InformationClass,
        /// The zone.
        zone: Zone,
    },
}

/// Checks the registered types for `zone`; `bundles` are the registered
/// bundle keys (the core's key counts as registered). Every problem is
/// returned, sorted by prefix.
#[must_use]
pub fn check_types(types: &[TypeSpec], zone: Zone, bundles: &[&str]) -> Vec<TypeError> {
    let mut sorted: Vec<&TypeSpec> = types.iter().collect();
    sorted.sort_by(|left, right| left.prefix.cmp(&right.prefix));
    let mut problems = Vec::new();
    for (index, spec) in sorted.iter().enumerate() {
        if !prefix_is_valid(&spec.prefix) {
            problems.push(TypeError::InvalidPrefix(spec.prefix.clone()));
        }
        if index > 0 && sorted[index - 1].prefix == spec.prefix {
            problems.push(TypeError::DuplicatePrefix(spec.prefix.clone()));
        }
        if spec.bundle != crate::registry::CORE && !bundles.contains(&spec.bundle.as_str()) {
            problems.push(TypeError::UnknownBundle {
                prefix: spec.prefix.clone(),
                bundle: spec.bundle.clone(),
            });
        }
        if !zone.admits(spec.class) {
            problems.push(TypeError::Refused {
                prefix: spec.prefix.clone(),
                class: spec.class,
                zone,
            });
        }
    }
    problems
}

/// Whether a badge may be shown in `zone` for an artifact of `class`
/// registered under a type of `type_class`. The artifact's class counts
/// only up to what the type declares: a resolver that reports a higher
/// class than its type hides the badge, it does not widen the zone.
#[must_use]
pub fn may_show(zone: Zone, type_class: InformationClass, artifact_class: InformationClass) -> bool {
    artifact_class <= type_class && zone.admits(artifact_class)
}

/// The two ends of a link in their stored order: links have no direction,
/// so `a` is always the smaller ID and a pair is stored once.
///
/// # Errors
///
/// [`RefError::SelfLink`] when both ends are the same artifact.
pub fn link_ends(one: RefId, other: RefId) -> Result<(RefId, RefId), RefError> {
    match one.cmp(&other) {
        std::cmp::Ordering::Less => Ok((one, other)),
        std::cmp::Ordering::Greater => Ok((other, one)),
        std::cmp::Ordering::Equal => Err(RefError::SelfLink),
    }
}

/// The end of the link `(a, b)` that is not `me`; `None` when `me` is
/// neither end.
#[must_use]
pub fn other_end<'link>(a: &'link RefId, b: &'link RefId, me: &RefId) -> Option<&'link RefId> {
    if a == me {
        Some(b)
    } else if b == me {
        Some(a)
    } else {
        None
    }
}

#[cfg(test)]
#[path = "reference_tests.rs"]
mod tests;
