use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{admin, home, teacher_sessions};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route.get("/admin/login", teacher_sessions::create);
    route
        .post("/admin/login", teacher_sessions::store)
        .middleware(Throttle::per_minute(5).bucket("teacher-login-ip"))
        .middleware(Throttle::per_minute(30).bucket("teacher-login").global());
    route.prefix("/admin").middleware(Authenticate).group(|route| {
        route.get("/", admin::index);
        route.post("/logout", teacher_sessions::destroy);
    });
    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
