use laravel::auth::{Authenticatable, Authenticated};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::exams;
use crate::models::Teacher;

#[laravel::query]
pub struct VersionFilters {
    before: Option<i64>,
}

#[laravel::query]
pub struct ItemFilters {
    after: Option<i32>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateVersion {
    #[validate(required, max_length(160))]
    title: String,
    description: Option<String>,
    #[validate(min_value(0))]
    duration_minutes: i32,
    feedback_mode: String,
    #[validate(min_value(0), max_value(30))]
    advance_seconds: i32,
    password_action: String,
    password: Option<Password>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct RejectVersion {
    #[validate(required, max_length(2000))]
    reason: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Availability {
    is_open: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct EditItem {
    direction: Option<i32>,
    use_current: Option<bool>,
}

pub async fn index(Query(filters): Query<VersionFilters>) -> laravel::Result<Page> {
    let mut versions = exams::list(filters.before).await?;
    let more = versions.len() > 20;
    versions.truncate(20);
    let next = if more {
        versions.last().map(|version| version.id)
    } else {
        None
    };
    Ok(inertia::render("Admin/Exams", props! { versions, next }).with_header("Cache-Control", "private, no-store"))
}

pub async fn edit(Params(id): Params<i64>, Query(filters): Query<ItemFilters>) -> laravel::Result<Page> {
    let version = exams::version(id).await?;
    let mut questions = exams::items(id, filters.after).await?;
    let more = questions.len() > 20;
    questions.truncate(20);
    let next = if more {
        questions.last().map(|question| question.position)
    } else {
        None
    };
    let base_url = laravel::config().app.url.trim_end_matches('/').to_owned();
    Ok(
        inertia::render("Admin/ExamVersion", props! { version, questions, next, base_url })
            .with_header("Cache-Control", "private, no-store"),
    )
}

pub async fn update(Params(id): Params<i64>, Valid(input): Valid<UpdateVersion>) -> laravel::Result<Json<Value>> {
    let password = match input.password_action.as_str() {
        "keep" => exams::PasswordChange::Keep,
        "clear" => exams::PasswordChange::Clear,
        "set" => input.password.map_or(exams::PasswordChange::Clear, |password| {
            exams::PasswordChange::Set(password.as_str().to_owned())
        }),
        _ => return Err(laravel::abort_with(422, "Thao tác mật khẩu không hợp lệ.")),
    };
    exams::save(
        id,
        exams::Settings {
            title: input.title,
            description: input.description,
            duration_minutes: input.duration_minutes,
            feedback_mode: input.feedback_mode,
            advance_seconds: input.advance_seconds,
            password,
        },
    )
    .await?;
    Ok(Json(json!({ "saved": true })))
}

pub async fn publish(
    Authenticated(teacher): Authenticated<Teacher>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<Value>> {
    let code = exams::publish(id, teacher.auth_id()).await?;
    let config = laravel::config();
    let base = config.app.url.trim_end_matches('/');
    Ok(Json(json!({ "code": code, "url": format!("{base}/q/{code}") })))
}

pub async fn reject(
    Authenticated(teacher): Authenticated<Teacher>,
    Params(id): Params<i64>,
    Valid(input): Valid<RejectVersion>,
) -> laravel::Result<Json<Value>> {
    exams::reject(id, teacher.auth_id(), &input.reason).await?;
    Ok(Json(json!({ "status": "rejected" })))
}

pub async fn fork(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    Ok(Json(json!({ "id": exams::fork(id).await? })))
}

pub async fn availability(Params(id): Params<i64>, Valid(input): Valid<Availability>) -> laravel::Result<Json<Value>> {
    exams::availability(id, input.is_open).await?;
    Ok(Json(json!({ "is_open": input.is_open })))
}

pub async fn update_item(
    Params((id, item)): Params<(i64, i64)>,
    Valid(input): Valid<EditItem>,
) -> laravel::Result<Json<Value>> {
    match (input.direction, input.use_current) {
        (Some(direction), None) => exams::swap(id, item, direction).await?,
        (None, Some(true)) => exams::update_item(id, item, true).await?,
        _ => return Err(laravel::abort(422)),
    }
    Ok(Json(json!({ "saved": true })))
}

pub async fn remove_item(Params((id, item)): Params<(i64, i64)>) -> laravel::Result<Json<Value>> {
    exams::update_item(id, item, false).await?;
    Ok(Json(json!({ "removed": true })))
}
