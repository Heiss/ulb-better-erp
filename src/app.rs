use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::identity::Identity;
use crate::http::middleware::{HandleInertiaRequests, example_middleware, sign_out_refused_accounts};
use crate::identity::{OIDC, Oidc, check_local_accounts};
use crate::models::User;
use crate::routes;
use crate::zones::{self, Zones};

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            // An invalid sign-in setting stops the start.
            app.social().extend(OIDC, |config| {
                let identity = config.section::<Identity>();
                if let Err(error) = check_local_accounts(identity.local_accounts, config.app.env.as_str()) {
                    panic!("{error}");
                }
                let endpoints = identity.oidc_endpoints();
                Oidc::new(endpoints.unwrap_or_else(|error| panic!("{error}")))
            });
        })
        .with_auth(|auth, _| {
            auth.session::<model::Users<User>>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .api(routes::api::routes)
                .channels(routes::channels::routes)
                .health("/up");
        })
        // Wrong bundle or command declarations stop the start (#13).
        .booted(|_| async { crate::registry::check().map_err(|problems| laravel::abort_with(500, problems)) })
        .with_middleware(|middleware, config| {
            // Wrong zone settings stop the start (#16): N holds no V3 setting,
            // V3 does not run without its networks.
            let settings = config
                .section::<Zones>()
                .check(zones::ZONE)
                .unwrap_or_else(|problems| panic!("{problems}"));
            // Exactly the proxies of TRUSTED_PROXIES, also when none: an empty
            // list also overrides the framework's "trust every caller" on
            // Laravel Cloud (#160, Z11).
            if let Err(error) = middleware.try_trust_proxies(settings.proxies.iter().map(ToString::to_string)) {
                panic!("{error}");
            }
            middleware.prepend(zones::zone_networks);
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware)
                    .append(sign_out_refused_accounts)
                    .append(zones::second_factor);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
