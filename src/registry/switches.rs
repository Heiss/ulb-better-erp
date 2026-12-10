//! Stored bundle switches and the middleware that hides a switched-off
//! bundle's views. The rule itself is `ulb_core::registry::is_on`.

use std::collections::BTreeMap;

use laravel::auth::Authenticate;
use laravel::http::{Next, Request, Response, middleware};
use laravel::model::{create, model, update};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde_json::Value;
use ulb_core::registry::{self as rules, Switch};
use ulb_core::{Classified, InformationClass};

use super::{Call, SpaceHook, SpaceOf, Views};
use crate::models::User;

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

/// Answers `404` for a view of a switched-off bundle. The space whose
/// switch decides is the route's `{space_id}`; else the space of the object
/// the one declared object parameter addresses, through its hook, which
/// answers `404` itself for an unknown or invisible object (#216); else
/// none, and only the instance switch counts. A guest is sent to sign in
/// before a hook runs. A parameter the bundle did not declare, or more than
/// one object parameter without `{space_id}`, is a server error: the view
/// never answers unchecked.
#[middleware]
pub async fn require_bundle(
    Params(params): Params<BTreeMap<String, String>>,
    request: Request,
    next: Next,
    views: &'static Views,
) -> laravel::Result<Response> {
    let bundle = views.bundle;
    let switches = switches_of(bundle).await?;
    // The instance switch first, before a hook loads an object (see
    // `registry::execute`).
    if !rules::is_on(bundle, None, &switches) {
        return Err(switched_off_view(bundle));
    }
    let space = if bundle == rules::CORE || params.contains_key(rules::SPACE) {
        params.get(rules::SPACE).and_then(|raw| raw.parse::<u64>().ok())
    } else {
        match object_param(views, &params)? {
            None => None,
            Some(find) => {
                let user: Option<User> = request.user().await?;
                let Some(user) = user else {
                    return Authenticate.handle(request, next).await;
                };
                let input = params
                    .iter()
                    .map(|(name, raw)| {
                        let value = raw
                            .parse::<u64>()
                            .map_or_else(|_| Value::from(raw.as_str()), Value::from);
                        (name.clone(), value)
                    })
                    .collect();
                find(&Call { user, input }).await?
            }
        }
    };
    if !rules::is_on(bundle, space, &switches) {
        return Err(switched_off_view(bundle));
    }
    Ok(next.run(request).await)
}

/// The refusal of a view whose bundle is off: `404` like a missing page, with
/// a message that tells it apart from the bundle's own `404` (an unknown
/// space or object), so the generic switch tests can see which one answered.
/// It names the bundle only; a hidden object answers its hook's plain `404`
/// before the switch is read.
pub fn switched_off_view(bundle: &str) -> laravel::Error {
    laravel::abort_with(404, format!("bundle `{bundle}` is switched off"))
}

/// The hook of the route's one object parameter, `None` when every
/// parameter is declared instance-wide.
///
/// # Errors
///
/// `500` for an undeclared parameter or more than one object parameter.
fn object_param(views: &Views, params: &BTreeMap<String, String>) -> laravel::Result<Option<SpaceHook>> {
    let mut found = None;
    for name in params.keys() {
        match views.param(name) {
            Some(SpaceOf::Instance) => {}
            Some(SpaceOf::Object(find)) if found.is_none() => found = Some(find),
            Some(SpaceOf::Object(_)) => {
                return Err(laravel::abort_with(
                    500,
                    format!(
                        "view of `{}` has two object parameters and no `{{space_id}}`",
                        views.bundle
                    ),
                ));
            }
            Some(SpaceOf::Path) | None => {
                return Err(laravel::abort_with(
                    500,
                    format!("view parameter `{name}` of `{}` declares no space", views.bundle),
                ));
            }
        }
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::object_param;
    use crate::registry::{Call, SpaceFuture, SpaceOf, ViewParam, Views};

    fn hook(_call: &Call) -> SpaceFuture<'_> {
        Box::pin(async { Ok(Some(7)) })
    }

    const VIEWS: Views = Views {
        bundle: "fixture",
        prefix: "/fixture",
        routes: |_| {},
        params: &[
            ViewParam {
                name: "note",
                space: SpaceOf::Object(hook),
            },
            ViewParam {
                name: "other",
                space: SpaceOf::Object(hook),
            },
            ViewParam {
                name: "tag",
                space: SpaceOf::Instance,
            },
            ViewParam {
                name: "path",
                space: SpaceOf::Path,
            },
        ],
    };

    fn params(names: &[&str]) -> BTreeMap<String, String> {
        names.iter().map(|name| ((*name).to_owned(), "1".to_owned())).collect()
    }

    fn status(names: &[&str]) -> Result<bool, u16> {
        object_param(&VIEWS, &params(names))
            .map(|found| found.is_some())
            .map_err(|error| error.status().as_u16())
    }

    /// #216: a view never answers unchecked; an undeclared parameter or two
    /// objects without `{space_id}` are a server error.
    #[test]
    fn the_view_finds_one_object_or_fails_closed() {
        assert_eq!(status(&[]), Ok(false));
        assert_eq!(status(&["tag"]), Ok(false));
        assert_eq!(status(&["note"]), Ok(true));
        assert_eq!(status(&["note", "tag"]), Ok(true));
        assert_eq!(status(&["note", "other"]), Err(500));
        assert_eq!(status(&["unknown"]), Err(500));
        assert_eq!(status(&["path"]), Err(500));
    }
}
