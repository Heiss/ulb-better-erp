//! Mail addresses (RFC 5321 `Mailbox`, the subset the platform accepts):
//! `local@domain` with a dot-atom local part and a host name of letters,
//! digits and hyphens. Quoted local parts and address literals are refused,
//! since no function mailbox or requester needs them and every header that
//! carries an address stays free of quoting rules.

use std::fmt;

use serde::{Deserialize, Serialize};

/// Longest address in bytes (RFC 5321 4.5.3.1.3, path minus brackets).
pub const MAX_LEN: usize = 254;
/// Longest local part in bytes (RFC 5321 4.5.3.1.1).
pub const MAX_LOCAL: usize = 64;
/// Longest display name in characters kept from a mail or a caller.
pub const MAX_NAME: usize = 100;

/// Why an address is refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AddressError {
    #[error("`{0}` is not a mail address of the form local@domain")]
    Invalid(String),
}

/// A checked mail address, stored as given except that the domain is
/// lower-cased (domains are case-insensitive, local parts are not).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Address(String);

/// Characters of `atext` (RFC 5322 3.2.3) besides letters and digits.
const ATEXT: &str = "!#$%&'*+-/=?^_`{|}~";

fn is_dot_atom(text: &str) -> bool {
    !text.is_empty()
        && text
            .split('.')
            .all(|atom| !atom.is_empty() && atom.chars().all(|c| c.is_ascii_alphanumeric() || ATEXT.contains(c)))
}

fn is_host(text: &str) -> bool {
    let labels: Vec<&str> = text.split('.').collect();
    labels.len() >= 2
        && labels.iter().all(|label| {
            (1..=63).contains(&label.len())
                && label.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                && !label.starts_with('-')
                && !label.ends_with('-')
        })
}

impl Address {
    /// An address from its text; surrounding white space is ignored.
    ///
    /// # Errors
    ///
    /// [`AddressError::Invalid`] for anything but `local@domain` as above.
    pub fn parse(text: &str) -> Result<Self, AddressError> {
        let trimmed = text.trim();
        let invalid = || AddressError::Invalid(text.chars().take(MAX_LEN).collect());
        if trimmed.len() > MAX_LEN {
            return Err(invalid());
        }
        let (local, domain) = trimmed.rsplit_once('@').ok_or_else(invalid)?;
        if local.len() > MAX_LOCAL || !is_dot_atom(local) || !is_host(domain) {
            return Err(invalid());
        }
        Ok(Self(format!("{local}@{}", domain.to_ascii_lowercase())))
    }

    /// The address text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The domain, lower case.
    #[must_use]
    pub fn domain(&self) -> &str {
        self.0.rsplit_once('@').map_or("", |(_, domain)| domain)
    }

    /// Whether both name the same mailbox: same local part, same domain.
    #[must_use]
    pub fn same_mailbox(&self, other: &Self) -> bool {
        self.0.eq_ignore_ascii_case(&other.0)
    }
}

impl fmt::Display for Address {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl TryFrom<String> for Address {
    type Error = AddressError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<Address> for String {
    fn from(value: Address) -> Self {
        value.0
    }
}

/// A display name as it may go into a header or the database: control
/// characters (line breaks included) become spaces, runs of white space
/// one space, at most [`MAX_NAME`] characters; `None` when nothing is left.
#[must_use]
pub fn clean_name(name: &str) -> Option<String> {
    let spaced: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
    let joined = spaced.split_whitespace().collect::<Vec<_>>().join(" ");
    let cut: String = joined.chars().take(MAX_NAME).collect();
    let cut = cut.trim_end().to_owned();
    (!cut.is_empty()).then_some(cut)
}

#[cfg(test)]
#[path = "address_tests.rs"]
mod tests;
