//! Organisation units and institutes (#7, STR-02, ORG-01, GRD-10, GRD-11).
//!
//! The rules live in the framework-free core (`ulb_core::org`); this module
//! stores the rows, loads them into an [`OrgTree`] and offers them over
//! JSON (REST) under `/api/org`. Decisions: `okf/architecture/organisation.md`.

mod console;
mod handlers;
mod models;
mod seed;

use laravel::auth::Authenticate;
use laravel::db;
use laravel::prelude::*;
use ulb_core::org::{Kind, OrgError, OrgTree, Share, Unit, UnitId};

pub use console::unit_by_ref;
pub use models::{OrgUnit, OrgUnitKind, OrgUnitMember, OrgUnitShare};
pub use seed::organisation;

/// Registers the JSON routes under `/api/org`; called from
/// `src/routes/web.rs`. They run in the `web` group (session and CSRF
/// token), because API tokens come later with #89; a token guard then
/// mounts the same routes for clients without a session [D].
pub fn routes(route: &mut Router) {
    route.prefix("/api/org").middleware(Authenticate).group(|route| {
        route.get("/kinds", handlers::kinds_index);
        route.post("/kinds", handlers::kinds_store);
        route.get("/units", handlers::units_index);
        route.post("/units", handlers::units_store);
        route.get("/units/{org_unit}", handlers::units_show);
        route.patch("/units/{org_unit}", handlers::units_update);
        route.delete("/units/{org_unit}", handlers::units_destroy);
        route.get("/units/{org_unit}/members", handlers::members_index);
        route.post("/units/{org_unit}/members", handlers::members_store);
        route.delete("/units/{org_unit}/members/{user}", handlers::members_destroy);
        route.get("/shares", handlers::shares_index);
        route.post("/shares", handlers::shares_store);
        route.delete("/shares/{org_unit_share}", handlers::shares_destroy);
    });
}

/// Loads every kind, unit and share into a validated tree. The tables hold
/// a few hundred rows even for a large organisation.
///
/// # Errors
///
/// A database error, or a server error if the stored rows do not form a
/// tree (the write paths prevent that).
pub async fn load_tree() -> laravel::Result<OrgTree> {
    let kinds = OrgUnitKind::all().await?;
    let key_of = |kind_id: u64| {
        kinds
            .iter()
            .find(|kind| kind.id == kind_id)
            .map(|kind| kind.key.clone())
            .unwrap_or_default()
    };
    let units = OrgUnit::all()
        .await?
        .into_iter()
        .map(|unit| Unit {
            id: unit.id,
            parent: unit.parent_id,
            kind: key_of(unit.kind_id),
        })
        .collect();
    let shares = OrgUnitShare::all()
        .await?
        .into_iter()
        .map(|share| Share {
            from: share.from_unit_id,
            to: share.to_unit_id,
        })
        .collect();
    let kinds = kinds
        .into_iter()
        .map(|kind| Kind {
            key: kind.key,
            label: kind.label,
            isolated: kind.isolated,
            owns_services: kind.owns_services,
        })
        .collect();
    OrgTree::new(kinds, units, shares)
        .map_err(|error| laravel::abort_with(500, format!("organisation data is inconsistent: {error}")))
}

/// The units a user belongs to; they decide what the user sees.
///
/// # Errors
///
/// A database error.
pub async fn units_of(user_id: u64) -> laravel::Result<Vec<UnitId>> {
    OrgUnitMember::query()
        .filter(OrgUnitMember::user_id.eq(user_id))
        .order_by(OrgUnitMember::org_unit_id)
        .pluck(OrgUnitMember::org_unit_id)
        .await
}

/// The units a user manages; they decide what the user may change.
///
/// # Errors
///
/// A database error.
pub async fn units_managed_by(user_id: u64) -> laravel::Result<Vec<UnitId>> {
    OrgUnitMember::query()
        .filter(OrgUnitMember::user_id.eq(user_id) & OrgUnitMember::manages.eq(true))
        .order_by(OrgUnitMember::org_unit_id)
        .pluck(OrgUnitMember::org_unit_id)
        .await
}

/// Advisory lock key shared by every write to the organisation tables.
const ORG_WRITE_LOCK: i64 = 7;

/// Runs a change under one transaction-level lock, so two concurrent writes
/// can never build a cycle or a duplicate that each check alone would miss.
async fn locked<T: Send>(change: impl AsyncFnOnce() -> laravel::Result<T> + Send) -> laravel::Result<T> {
    let key = ORG_WRITE_LOCK;
    db::transaction(async |tx| {
        db::query!(tx, "SELECT pg_advisory_xact_lock({key})")
            .statement()
            .await?;
        change().await
    })
    .await
}

/// Loads the tree and refuses (`403`) unless the user manages `unit`.
async fn require_manager(user_id: u64, unit: UnitId) -> laravel::Result<OrgTree> {
    let tree = load_tree().await?;
    let managed = units_managed_by(user_id).await?;
    laravel::abort_unless(tree.can_manage(&managed, unit), 403)?;
    Ok(tree)
}

fn rejected(error: &OrgError) -> laravel::Error {
    laravel::abort_with(422, error.to_string())
}
