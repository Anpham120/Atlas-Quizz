use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::exams;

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

pub async fn details(Params(code): Params<String>) -> laravel::Result<Page> {
    let exam = exams::public_details(&code).await?;
    Ok(inertia::render("Exam/Details", props! { exam }))
}
