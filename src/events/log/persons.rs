//! Person fields of artifact types (#208, RCH-02,
//! `okf/architecture/roles.md`).
//!
//! A type whose artifacts name persons in their state, such as an
//! assignee or a reviewer, registers a [`PersonFields`] in its own file
//! with `inventory::submit!`. The history then replaces the value of such
//! a top-level field in `before` and `after` by [`HIDDEN`] for every
//! viewer who may not see that person, under the same rules as the actor
//! ([`super::hide_actors`]): seeing an artifact is not seeing who works on
//! it.
//!
//! A person field holds an account ID, a name of an external person (a
//! string), `null`, or a list of those; [`check`] refuses any other value
//! at append time, and it refuses a top-level field whose name says it
//! holds a person ([`looks_like_person`]) unless the type declares it, so
//! a bundle cannot forget the declaration.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;
use ulb_core::events::REDACTED;

use super::EventView;

/// What the history shows instead of a person the viewer may not see.
pub const HIDDEN: &str = "hidden";

/// An artifact type whose state names persons.
#[derive(Debug)]
pub struct PersonFields {
    /// Prefix of the type's IDs; an `ArtifactType` with it must exist.
    pub prefix: &'static str,
    /// The top-level fields of `before` and `after` that name persons.
    pub fields: &'static [&'static str],
    /// Top-level fields whose name looks like a person
    /// ([`looks_like_person`]) but that hold none, such as a unit's
    /// `owner_unit`; each with the reason in the type's own file.
    pub not_persons: &'static [&'static str],
}

inventory::collect!(PersonFields);

/// The declaration of `prefix`, `None` for a type without person fields.
#[must_use]
pub fn of(prefix: &str) -> Option<&'static PersonFields> {
    inventory::iter::<PersonFields>
        .into_iter()
        .find(|kind| kind.prefix == prefix)
}

/// Words that make a field name a person field: `assignee`,
/// `reviewer_ids`, `created_by`, `assignedTo`; also in plural.
const PERSON_WORDS: [&str; 19] = [
    "account",
    "approver",
    "assigned",
    "assignee",
    "author",
    "by",
    "creator",
    "editor",
    "member",
    "owner",
    "participant",
    "person",
    "reporter",
    "requester",
    "responsible",
    "reviewer",
    "user",
    "watcher",
    "worker",
];

/// Whether the name of a top-level field says it holds a person: one of
/// its words, split at `_`, `-`, `.` and lower-to-upper case changes, is a
/// person word, also in plural.
#[must_use]
pub fn looks_like_person(field: &str) -> bool {
    words(field).iter().any(|word| {
        let singular = word.strip_suffix('s').unwrap_or(word);
        PERSON_WORDS.contains(&word.as_str()) || PERSON_WORDS.contains(&singular)
    })
}

fn words(field: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut current = String::new();
    let mut previous_lower = false;
    for character in field.chars() {
        if !character.is_alphanumeric() {
            words.push(std::mem::take(&mut current));
            previous_lower = false;
            continue;
        }
        if character.is_uppercase() && previous_lower {
            words.push(std::mem::take(&mut current));
        }
        previous_lower = character.is_lowercase() || character.is_numeric();
        current.extend(character.to_lowercase());
    }
    words.push(current);
    words.retain(|word| !word.is_empty());
    words
}

/// Why an event's values are refused.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PersonFieldError {
    /// A field looks like a person but the type does not declare it.
    #[error(
        "`{field}` of type `{prefix}` names a person: declare it in the type's `PersonFields` (or as not a person)"
    )]
    Undeclared {
        /// The type.
        prefix: String,
        /// The field.
        field: String,
    },
    /// A person field holds something other than an account ID, a name,
    /// `null` or a list of those.
    #[error("person field `{field}` of type `{prefix}` holds an account ID, a name, null or a list of those")]
    Value {
        /// The type.
        prefix: String,
        /// The field.
        field: String,
    },
}

/// Checks the top-level fields of `before` and `after` of an event of
/// `prefix`: every field that looks like a person is declared, every
/// person field holds an allowed value.
///
/// # Errors
///
/// The first field that breaks a rule.
pub fn check(prefix: &str, sides: [Option<&Value>; 2]) -> Result<(), PersonFieldError> {
    let declared = of(prefix);
    let fields = declared.map_or(&[][..], |kind| kind.fields);
    let not_persons = declared.map_or(&[][..], |kind| kind.not_persons);
    for object in sides.into_iter().flatten().filter_map(Value::as_object) {
        for (field, value) in object {
            if fields.contains(&field.as_str()) {
                if !allowed(value, true) {
                    return Err(PersonFieldError::Value {
                        prefix: prefix.to_owned(),
                        field: field.clone(),
                    });
                }
            } else if looks_like_person(field) && !not_persons.contains(&field.as_str()) {
                return Err(PersonFieldError::Undeclared {
                    prefix: prefix.to_owned(),
                    field: field.clone(),
                });
            }
        }
    }
    Ok(())
}

fn allowed(value: &Value, list: bool) -> bool {
    match value {
        Value::Null | Value::String(_) => true,
        Value::Number(number) => number.as_u64().is_some(),
        Value::Array(items) => list && items.iter().all(|item| allowed(item, false)),
        Value::Bool(_) | Value::Object(_) => false,
    }
}

/// The persons one value names: account IDs and external names.
fn persons(value: &Value, accounts: &mut BTreeSet<u64>, names: &mut BTreeSet<String>) {
    match value {
        Value::Number(number) => accounts.extend(number.as_u64()),
        Value::String(name) if name != REDACTED => {
            names.insert(name.clone());
        }
        Value::Array(items) => items.iter().for_each(|item| persons(item, accounts, names)),
        _ => {}
    }
}

/// Who a viewer sees among the persons of one page of events.
#[derive(Debug, Default)]
pub struct Sight {
    /// Accounts the viewer sees as persons.
    pub accounts: BTreeSet<u64>,
    /// External names (per source) linked to an account.
    pub links: BTreeMap<(String, String), u64>,
    /// Whether the viewer sees unlinked external names.
    pub names: bool,
}

/// The value of one person field as `sight` allows the viewer to see it
/// in an event of `source`: every account or name the viewer may not see
/// becomes [`HIDDEN`]; `null` and a redacted value stay; any other value,
/// which [`check`] refuses, is hidden as a whole.
#[must_use]
pub fn shown(value: &Value, source: &str, sight: &Sight) -> Value {
    let hidden = || Value::String(HIDDEN.to_owned());
    match value {
        Value::Null => Value::Null,
        Value::String(name) if name == REDACTED => value.clone(),
        Value::Number(number) => match number.as_u64() {
            Some(id) if sight.accounts.contains(&id) => value.clone(),
            _ => hidden(),
        },
        Value::String(name) => match sight.links.get(&(source.to_owned(), name.clone())) {
            Some(id) if sight.accounts.contains(id) => value.clone(),
            Some(_) => hidden(),
            None if sight.names => value.clone(),
            None => hidden(),
        },
        Value::Array(items) => Value::Array(items.iter().map(|item| shown(item, source, sight)).collect()),
        Value::Bool(_) | Value::Object(_) => hidden(),
    }
}

/// Replaces in place the person fields of one side of an event.
pub fn hide_side(side: &mut Value, fields: &[&str], source: &str, sight: &Sight) {
    if let Some(object) = side.as_object_mut() {
        for field in fields {
            if let Some(value) = object.get_mut(*field) {
                *value = shown(value, source, sight);
            }
        }
    }
}

/// RCH-02 (#208): replaces every person in the person fields of `events`
/// that `viewer_id` may not see by [`HIDDEN`], under the rules of the
/// actor: an account by `crate::org::persons_seen_by`, an external name
/// linked to an account as that account, any other name only for viewers
/// who see the persons of the artifact's owning unit.
pub(super) async fn hide(
    viewer_id: u64,
    artifact: &ulb_core::reference::RefId,
    events: &mut [EventView],
) -> laravel::Result<()> {
    let Some(kind) = of(artifact.prefix()) else {
        return Ok(());
    };
    let mut accounts = BTreeSet::new();
    let mut external = BTreeSet::new();
    for event in events.iter() {
        let mut names = BTreeSet::new();
        for side in [&event.before, &event.after].into_iter().flatten() {
            for field in kind.fields {
                if let Some(value) = side.get(*field) {
                    persons(value, &mut accounts, &mut names);
                }
            }
        }
        external.extend(names.into_iter().map(|name| (event.source.clone(), name)));
    }
    if accounts.is_empty() && external.is_empty() {
        return Ok(());
    }
    let links = super::identities::linked(&external).await?;
    accounts.extend(links.values().copied());
    let unlinked = external.iter().any(|key| !links.contains_key(key));
    let sight = Sight {
        accounts: if accounts.is_empty() {
            BTreeSet::new()
        } else {
            crate::org::persons_seen_by(viewer_id, &accounts).await?
        },
        links,
        names: unlinked && super::sees_owners_persons(viewer_id, artifact).await?,
    };
    for event in events.iter_mut() {
        for side in [&mut event.before, &mut event.after].into_iter().flatten() {
            hide_side(side, kind.fields, &event.source, &sight);
        }
    }
    Ok(())
}

/// Problems of the registered person fields: a prefix registered twice or
/// without an artifact type, an empty or repeated field, a field both a
/// person and not one. Empty when all is well.
#[must_use]
pub fn problems() -> Vec<String> {
    let mut problems = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for kind in inventory::iter::<PersonFields> {
        if seen.contains(&kind.prefix) {
            problems.push(format!("person fields of `{}` are registered twice", kind.prefix));
        }
        seen.push(kind.prefix);
        if crate::references::type_of(kind.prefix).is_none() {
            problems.push(format!("person fields of `{}` have no artifact type", kind.prefix));
        }
        if kind.fields.is_empty() {
            problems.push(format!("person fields of `{}` name no field", kind.prefix));
        }
        let mut fields: Vec<&str> = Vec::new();
        for field in kind.fields.iter().chain(kind.not_persons) {
            if field.is_empty() || fields.contains(field) {
                problems.push(format!(
                    "person field `{field}` of `{}` is empty or repeated",
                    kind.prefix
                ));
            }
            fields.push(field);
        }
    }
    problems
}

#[cfg(test)]
#[path = "persons_tests.rs"]
mod tests;
