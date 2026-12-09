use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};
use tokio::sync::Semaphore;

use crate::actions::drafts;
use crate::imports::QuestionInput;

static IMPORT_WORKERS: Semaphore = Semaphore::const_new(2);

#[laravel::query]
pub struct QueueFilters {
    before: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct CreateDraft {
    #[validate(required, max_length(160))]
    title: String,
    source: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportBatch {
    #[validate(required, max_length(128))]
    idempotency_key: String,
    questions: Vec<QuestionInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct BankSelection {
    version_id: i64,
}

pub async fn index(Query(filters): Query<QueueFilters>) -> laravel::Result<Page> {
    let mut entries = drafts::queue(filters.before).await?;
    let more = entries.len() > 20;
    entries.truncate(20);
    let next = if more {
        entries.last().map(|entry| entry.id)
    } else {
        None
    };
    Ok(inertia::render("Admin/Review", props! { entries, next }).with_header("Cache-Control", "private, no-store"))
}

pub async fn store(Valid(input): Valid<CreateDraft>) -> laravel::Result<Json<Value>> {
    let source = match input.source.as_deref() {
        None | Some("manual") => drafts::Source::Manual,
        Some("txt") => drafts::Source::Txt,
        _ => return Err(laravel::abort_with(422, "Nguồn đề không hợp lệ.")),
    };
    let id = drafts::create(&input.title, source).await?;
    Ok(Json(json!({ "id": id })))
}

pub async fn batch(
    Params(id): Params<i64>,
    Valid(input): Valid<ImportBatch>,
) -> laravel::Result<Json<drafts::BatchReceipt>> {
    let _permit = IMPORT_WORKERS.try_acquire().map_err(|_| laravel::abort(429))?;
    Ok(Json(
        drafts::add_batch(id, &input.idempotency_key, input.questions).await?,
    ))
}

pub async fn attach(Params(id): Params<i64>, Valid(input): Valid<BankSelection>) -> laravel::Result<Json<Value>> {
    drafts::add_from_bank(id, input.version_id).await?;
    Ok(Json(json!({ "attached": true })))
}

pub async fn submit(Params(id): Params<i64>) -> laravel::Result<Json<Value>> {
    drafts::submit(id).await?;
    Ok(Json(json!({ "status": "pending_review" })))
}
