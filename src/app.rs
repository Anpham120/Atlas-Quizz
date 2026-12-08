use laravel::foundation::ApplicationBuilder;
use laravel::{Application, inertia, time::ToSpan};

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
        .with_ticks(|ticks, _| {
            ticks
                .every(5.seconds(), crate::actions::answers::expire_due)
                .name("atlas-expire-attempts")
                .when(|host| host.is_server());
        })
        .with_middleware(|middleware, config| {
            if config.section::<crate::config::atlas::Atlas>().local_metrics {
                middleware.append(crate::telemetry::observe);
            }
            if config.section::<crate::config::atlas::Atlas>().trust_local_proxy {
                middleware.trust_proxies(["127.0.0.1/32", "::1/128"]);
            }
            middleware.web(|web| {
                web.append(inertia::middleware(HandleInertiaRequests));
            });
        })
}

pub fn create() -> Application {
    configure().create()
}
