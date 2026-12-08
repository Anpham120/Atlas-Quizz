use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::questions;
use crate::imports::QuestionInput;

#[laravel::query]
pub struct Filters {
    #[validate(max_length(120))]
    search: Option<String>,
    before: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveQuestion {
    question: QuestionInput,
    expected_version_id: Option<i64>,
}

pub async fn index(Query(filters): Query<Filters>) -> laravel::Result<Page> {
    let search = filters.search.unwrap_or_default();
    let bank = questions::list(&search, filters.before).await?;
    Ok(inertia::render("Admin/Questions", props! { bank, search }).with_header("Cache-Control", "private, no-store"))
}

pub async fn list(Query(filters): Query<Filters>) -> laravel::Result<Json<questions::QuestionPage>> {
    Ok(Json(
        questions::list(filters.search.as_deref().unwrap_or_default(), filters.before).await?,
    ))
}

pub async fn show(Params(version): Params<i64>) -> laravel::Result<Json<Vec<questions::StoredOption>>> {
    Ok(Json(questions::options(version).await?))
}

pub async fn store(Valid(input): Valid<SaveQuestion>) -> laravel::Result<Json<Value>> {
    save(None, input.question).await
}

pub async fn update(Params(id): Params<i64>, Valid(input): Valid<SaveQuestion>) -> laravel::Result<Json<Value>> {
    let expected = input
        .expected_version_id
        .ok_or_else(|| laravel::abort_with(422, "Thiếu phiên bản câu hỏi."))?;
    save(Some((id, expected)), input.question).await
}

pub async fn archive(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    questions::archive(id).await?;
    Ok(Json(json!({ "archived": true })))
}

async fn save(previous: Option<(i64, i64)>, question: QuestionInput) -> laravel::Result<Json<Value>> {
    let (id, version_id) = questions::save(previous, question).await?;
    Ok(Json(json!({ "id": id, "version_id": version_id })))
}
