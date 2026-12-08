//! Stored bundle switches and the middleware that hides a switched-off
//! bundle's views. The rule itself is `ulb_core::registry::is_on`.

use std::collections::BTreeMap;

use laravel::http::{Next, Request, Response, middleware};
use laravel::model::{create, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use ulb_core::registry::{self as rules, Switch};
use ulb_core::{Classified, InformationClass};

/// A bundle switched on or off for the instance (`space_id` 0) or a space.
/// Rows exist only for switches someone set; no row means on.
#[model(table = "bundle_switches")]
pub struct BundleSwitch {
    pub id: u64,
    pub bundle: String,
    pub space_id: u64,
    pub enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// Which bundles are on per instance or space: configuration, intranet [D].
impl Classified for BundleSwitch {
    const CLASS: InformationClass = InformationClass::V2;
}

/// The stored switches of one bundle.
///
/// # Errors
///
/// A database error.
pub async fn switches_of(bundle: &str) -> laravel::Result<Vec<Switch>> {
    Ok(BundleSwitch::query()
        .filter(BundleSwitch::bundle.eq(bundle))
        .get()
        .await?
        .into_iter()
        .map(to_switch)
        .collect())
}

/// Every stored switch.
///
/// # Errors
///
/// A database error.
pub async fn all_switches() -> laravel::Result<Vec<Switch>> {
    Ok(BundleSwitch::query()
        .order_by(BundleSwitch::id)
        .get()
        .await?
        .into_iter()
        .map(to_switch)
        .collect())
}

fn to_switch(row: BundleSwitch) -> Switch {
    Switch {
        bundle: row.bundle,
        space: row.space_id,
        enabled: row.enabled,
    }
}

/// Switches `bundle` on or off for the instance (`space` 0) or a space.
///
/// # Errors
///
/// A database error.
pub async fn set_switch(bundle: &str, space: u64, enabled: bool) -> laravel::Result<()> {
    let existing = BundleSwitch::query()
        .filter(BundleSwitch::bundle.eq(bundle) & BundleSwitch::space_id.eq(space))
        .first()
        .await?;
    match existing {
        Some(mut row) => {
            update!(row { enabled: enabled }).await?;
        }
        None => {
            create!(BundleSwitch {
                bundle: bundle,
                space_id: space,
                enabled: enabled
            })
            .await?;
        }
    }
    Ok(())
}

/// Answers `404` for a view of a switched-off bundle; the space is the
/// route parameter `{space_id}` if the route has one.
#[middleware]
pub async fn require_bundle(
    Params(params): Params<BTreeMap<String, String>>,
    request: Request,
    next: Next,
    bundle: &'static str,
) -> laravel::Result<Response> {
    let space = params.get("space_id").and_then(|raw| raw.parse::<u64>().ok());
    laravel::abort_unless(rules::is_on(bundle, space, &switches_of(bundle).await?), 404)?;
    Ok(next.run(request).await)
}
