use laravel::cookie::{Cookie, SameSite};
use laravel::hash::Password;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::validation::ValidRequest;

use crate::actions::attempts;

#[laravel::input]
#[validate(anyone)]
pub struct Join {
    #[validate(required, max_length(120))]
    participant_name: String,
    password: Option<Password>,
}

pub async fn join(Params(code): Params<String>, validated: ValidRequest<Join>) -> laravel::Result<Response> {
    let (input, request) = validated.into_parts();
    let nonce = request
        .headers()
        .get("Idempotency-Key")
        .and_then(|value| value.to_str().ok())
        .ok_or_else(|| laravel::abort_with(422, "Thiếu khóa bắt đầu làm bài."))?;
    let (attempt, token) = attempts::join(&code, nonce, &input.participant_name, input.password, request.ip()).await?;
    let cookie = Cookie::new(attempts::cookie_name(attempt.id), token)
        .http_only(true)
        .same_site(SameSite::Lax)
        .max_age(30.days());
    Ok(Json(attempt)
        .into_response()
        .with_cookie(cookie)
        .with_header("Cache-Control", "private, no-store"))
}

pub async fn show(Params(id): Params<i64>, request: Request) -> laravel::Result<Response> {
    let token = token(&request, id)?;
    let attempt = attempts::authorized_status(id, &token).await?;
    if attempt.status != "in_progress" {
        return Ok(Redirect::to(format!("/result/{id}"))
            .into_response()
            .with_header("Cache-Control", "private, no-store"));
    }
    let chunk = crate::actions::answers::list(id, &token, None).await?;
    Ok(inertia::render("Exam/Attempt", props! { attempt, chunk })
        .into_response()
        .with_header("Cache-Control", "private, no-store"))
}

#[laravel::query]
pub struct ChunkFilter {
    after: Option<i32>,
}

#[laravel::input]
#[validate(anyone)]
pub struct AnswerInput {
    selected_option_id: Option<i64>,
    #[validate(min_value(1))]
    revision: i64,
}

pub async fn status(Params(id): Params<i64>, request: Request) -> laravel::Result<Response> {
    private_json(attempts::authorized_status(id, &token(&request, id)?).await)
}

pub async fn questions(
    Params(id): Params<i64>,
    Query(filters): Query<ChunkFilter>,
    request: Request,
) -> laravel::Result<Response> {
    private_json(crate::actions::answers::list(id, &token(&request, id)?, filters.after).await)
}

pub async fn save(
    Params((id, question)): Params<(i64, i64)>,
    validated: ValidRequest<AnswerInput>,
) -> laravel::Result<Response> {
    save_answer(id, question, validated, false).await
}

pub async fn confirm(
    Params((id, question)): Params<(i64, i64)>,
    validated: ValidRequest<AnswerInput>,
) -> laravel::Result<Response> {
    save_answer(id, question, validated, true).await
}

pub async fn submit(Params(id): Params<i64>, request: Request) -> laravel::Result<Response> {
    let token = token(&request, id)?;
    crate::actions::answers::submit(id, &token).await?;
    private_json(crate::actions::results::summary(id, &token).await)
}

pub async fn heartbeat(Params(id): Params<i64>, request: Request) -> laravel::Result<Response> {
    crate::actions::answers::heartbeat(id, &token(&request, id)?).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}

pub async fn result_json(Params(id): Params<i64>, request: Request) -> laravel::Result<Response> {
    private_json(crate::actions::results::summary(id, &token(&request, id)?).await)
}

pub async fn result(Params(id): Params<i64>, request: Request) -> laravel::Result<Page> {
    let summary = crate::actions::results::summary(id, &token(&request, id)?).await?;
    let details = crate::actions::results::review(id, crate::actions::results::ReviewFilter::All, None).await?;
    Ok(
        inertia::render("Exam/Result", props! { summary, details, teacher => false })
            .with_header("Cache-Control", "private, no-store"),
    )
}

pub async fn review(
    Params(id): Params<i64>,
    Query(query): Query<super::results::ReviewQuery>,
    request: Request,
) -> laravel::Result<Response> {
    crate::actions::results::summary(id, &token(&request, id)?).await?;
    private_json(crate::actions::results::review(id, query.filter.unwrap_or_default(), query.after).await)
}

async fn save_answer(
    id: i64,
    question: i64,
    validated: ValidRequest<AnswerInput>,
    confirm: bool,
) -> laravel::Result<Response> {
    let (input, request) = validated.into_parts();
    private_json(
        crate::actions::answers::save(
            id,
            &token(&request, id)?,
            question,
            input.selected_option_id,
            input.revision,
            confirm,
        )
        .await,
    )
}

fn token(request: &Request, id: i64) -> laravel::Result<String> {
    request
        .cookie(&attempts::cookie_name(id))
        .ok_or_else(|| laravel::abort(404))
}

fn private_json<T: serde::Serialize>(result: laravel::Result<T>) -> laravel::Result<Response> {
    Ok(Json(result?)
        .into_response()
        .with_header("Cache-Control", "private, no-store"))
}
