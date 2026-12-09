use laravel::http::header;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{attempts, exams};

#[laravel::query]
pub struct PublicFilters {
    #[validate(max_length(120))]
    search: Option<String>,
    before: Option<i64>,
}

pub async fn show(Query(filters): Query<PublicFilters>) -> laravel::Result<Page> {
    let search = filters.search.unwrap_or_default();
    let listing = exams::public_list(&search, filters.before).await?;
    Ok(inertia::render("Home", props! { listing, search }))
}

pub async fn details(Params(code): Params<String>, request: Request) -> laravel::Result<Page> {
    let exam = exams::public_details(&code).await?;
    let credentials = request
        .headers()
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .filter_map(|pair| {
            let (name, _) = pair.trim().split_once('=')?;
            let id = attempts::cookie_attempt_id(name)?;
            request.cookie(&attempts::cookie_name(id)).map(|token| (id, token))
        })
        .collect();
    let resume = attempts::resume_for_exam(exam.id, credentials).await?;
    Ok(inertia::render("Exam/Details", props! { exam, resume }).with_header("Cache-Control", "private, no-store"))
}
