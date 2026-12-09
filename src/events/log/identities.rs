//! Links of external persons to accounts (#207, RCH-02,
//! `okf/architecture/roles.md`).
//!
//! A bundle that syncs an external system, such as GitLab, calls [`link`]
//! when it knows which account a person of that system is. The history
//! then shows that person's events, also the ones stored before the link,
//! as the account's, so the RCH-02 rule for accounts applies to them.

use std::collections::{BTreeMap, BTreeSet};

use laravel::db;
use laravel::model::model;
use laravel::time::Timestamp;
use ulb_core::events::{self as rules, EventError};
use ulb_core::{Classified, InformationClass};

/// The account of one person of an external source.
#[model(table = "external_identities")]
pub struct ExternalIdentity {
    pub id: u64,
    pub source: String,
    pub name: String,
    pub user_id: u64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// A link names a person of another system and their account: intranet
/// data like the accounts themselves [D].
impl Classified for ExternalIdentity {
    const CLASS: InformationClass = InformationClass::V2;
}

/// Links the person `name` of `source` to the account `user_id`; a link of
/// the same person replaces the earlier one.
///
/// # Errors
///
/// `Ok(Err(..))` when the source or the name breaks the rules of
/// `ulb_core::events::check_link`; a database error.
pub async fn link(source: &str, name: &str, user_id: u64) -> laravel::Result<Result<(), EventError>> {
    if let Err(error) = rules::check_link(source, name) {
        return Ok(Err(error));
    }
    let now = laravel::now().timestamp();
    let user_id = i64::try_from(user_id).map_err(|_| laravel::abort_with(500, "account ID out of range"))?;
    db::query!(
        "INSERT INTO external_identities (source, name, user_id, created_at, updated_at)
         VALUES ({source}, {name}, {user_id}, {now}, {now})
         ON CONFLICT (source, name) DO UPDATE SET user_id = EXCLUDED.user_id, updated_at = EXCLUDED.updated_at"
    )
    .statement()
    .await?;
    Ok(Ok(()))
}

/// The accounts linked to the persons `wanted`, each a pair of source and
/// name; persons without a link are left out.
///
/// # Errors
///
/// A database error.
pub async fn linked(wanted: &BTreeSet<(String, String)>) -> laravel::Result<BTreeMap<(String, String), u64>> {
    if wanted.is_empty() {
        return Ok(BTreeMap::new());
    }
    let sources: Vec<String> = wanted
        .iter()
        .map(|(source, _)| source.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let names: Vec<String> = wanted
        .iter()
        .map(|(_, name)| name.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    Ok(ExternalIdentity::query()
        .filter(ExternalIdentity::source.is_in(sources) & ExternalIdentity::name.is_in(names))
        .get()
        .await?
        .into_iter()
        .map(|row| ((row.source, row.name), row.user_id))
        .filter(|(person, _)| wanted.contains(person))
        .collect())
}

#[cfg(test)]
mod tests {
    use ulb_core::{Definition, InformationClass, Zone};

    use super::ExternalIdentity;

    #[test]
    fn links_are_intranet_rows_of_zone_n() {
        let definition = Definition::of::<ExternalIdentity>("external_identities");
        assert_eq!(definition.check(Zone::N), Ok(InformationClass::V2));
    }
}
