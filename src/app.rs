use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia};

use crate::http::middleware::HandleInertiaRequests;
use crate::models::Teachers;
use crate::routes;

laravel::db::migrations!(fn migrations = "database/migrations");

pub fn configure() -> ApplicationBuilder {
    Application::configure()
        .with_config(|config, _| {
            config.session.driver = laravel::config::session::Driver::Database;
            config.cache.default = "database".into();
            config.session.encrypt = true;
            config.session.http_only = true;
            if config.app.env.is_production() {
                config.session.secure = Some(true);
            }
        })
        .with_migrations(migrations())
        .with_schema(laravel::db::schema!("database/schema"))
        .with_services(|services| {
            services.instance(Teachers);
        })
        .with_auth(|auth, _| {
            auth.session::<Teachers>();
        })
        .with_routing(|routing, _| {
            routing
                .web(routes::web::routes)
                .routes(routes::health::routes)
                .health("/healthz");
        })
        .with_middleware(|middleware, _| {
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
