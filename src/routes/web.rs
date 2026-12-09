use laravel::auth::Authenticate;
use laravel::http::middleware::PreventRequestForgery;
use laravel::http::middleware::{CacheHeaders, ConvertEmptyStringsToNull, Throttle, TrimStrings};
use laravel::prelude::*;
use laravel::session::StartSession;

use crate::http::handlers::{
    admin, attempts, connections, drafts, exams, home, imports, participant_leaderboard, questions, results,
    teacher_sessions,
};
use crate::http::middleware::{limit_exam_joins, participant_csrf, participant_entry_session, participant_session};

pub fn routes(route: &mut Router) {
    route.get("/", home::show);
    route
        .get("/q/{code}", home::details)
        .without_middleware::<StartSession>()
        .without_middleware::<PreventRequestForgery>()
        .middleware((participant_entry_session, participant_csrf));
    route.get("/exam/{id}", attempts::show);
    route.get("/result/{id}", attempts::result);
    route.get("/result/{id}/leaderboard", participant_leaderboard::show);
    route
        .prefix("/api/v1")
        .without_middleware::<StartSession>()
        .without_middleware::<PreventRequestForgery>()
        .middleware((participant_session, participant_csrf))
        .group(|route| {
            route.prefix("/attempts/{id}").group(|route| {
                route.get("/", attempts::status);
                route.get("/questions", attempts::questions);
                route.put("/answers/{question}", attempts::save);
                route.post("/answers/{question}/confirm", attempts::confirm);
                route.post("/heartbeat", attempts::heartbeat);
                route.post("/submit", attempts::submit);
                route.get("/result", attempts::result_json);
                route.get("/review", attempts::review);
            });
            route
                .post("/public/exams/{code}/join", attempts::join)
                .middleware(limit_exam_joins);
        });
    route.get("/admin/login", teacher_sessions::create);
    route
        .post("/admin/login", teacher_sessions::store)
        .middleware(Throttle::per_minute(5).bucket("teacher-login-ip"))
        .middleware(Throttle::per_minute(30).bucket("teacher-login").global());
    route.prefix("/admin").middleware(Authenticate).group(|route| {
        route.get("/", admin::index);
        route.post("/logout", teacher_sessions::destroy);
        route.get("/questions", questions::index);
        route.get("/import", imports::create);
        route.get("/review", drafts::index);
        route.get("/review/{id}", exams::edit);
        route.get("/exams", exams::index);
        route.get("/connect", connections::index);
        route.get("/exams/{exam}/results", results::dashboard);
        route.get("/attempts/{id}/review", results::show);
    });
    route
        .prefix("/api/v1/admin")
        .middleware(Authenticate)
        .middleware(CacheHeaders::new().private().no_store())
        .group(|route| {
            route.get("/questions", questions::list);
            route.post("/connections", connections::store);
            route.delete("/connections/{id}", connections::destroy);
            route.get("/question-versions/{version}/options", questions::show);
            route.get("/exam-versions/{version}/attempts", results::attempts);
            route.get("/exam-versions/{version}/leaderboard", results::leaderboard);
            route.get("/attempts/{id}/review", results::review);
            route.post("/questions", questions::store);
            route.patch("/questions/{id}", questions::update);
            route.delete("/questions/{id}", questions::archive);
            route
                .post("/import/parse", imports::preview)
                .without_middleware::<TrimStrings>()
                .without_middleware::<ConvertEmptyStringsToNull>()
                .middleware(Throttle::per_minute(60).bucket("import-preview"));
            route.post("/drafts", drafts::store);
            route
                .post("/drafts/{id}/batches", drafts::batch)
                .middleware(Throttle::per_minute(60).bucket("import-batches"));
            route.post("/drafts/{id}/questions", drafts::attach);
            route.post("/drafts/{id}/submit", drafts::submit);
            route.patch("/drafts/{id}", exams::update);
            route.post("/drafts/{id}/publish", exams::publish);
            route.post("/drafts/{id}/reject", exams::reject);
            route.post("/exam-versions/{id}/fork", exams::fork);
            route.patch("/drafts/{id}/questions/{item}", exams::update_item);
            route.delete("/drafts/{id}/questions/{item}", exams::remove_item);
            route.patch("/exams/{id}/availability", exams::availability);
        });
    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
