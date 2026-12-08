use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, model};

use crate::config::identity::Identity;
use crate::http::middleware::{HandleInertiaRequests, example_middleware, sign_out_refused_accounts};
use crate::identity::{OIDC, Oidc};
use crate::models::User;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|app| {
            // An invalid identity provider setting stops the start.
            app.social().extend(OIDC, |config| {
                let endpoints = config.section::<Identity>().oidc_endpoints();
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
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests))
                    .append(example_middleware)
                    .append(sign_out_refused_accounts);
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
