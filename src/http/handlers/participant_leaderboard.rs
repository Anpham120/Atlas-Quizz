use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use super::attempts::token;
use crate::actions::results;

#[laravel::query]
pub struct Cursor {
    after: Option<i64>,
}

pub async fn show(Params(id): Params<i64>, Query(cursor): Query<Cursor>, request: Request) -> laravel::Result<Page> {
    let summary = results::summary(id, &token(&request, id)?).await?;
    let ranking = results::participant_leaderboard(&summary, cursor.after).await?;
    Ok(inertia::render(
        "Exam/Leaderboard",
        props! { attempt_id => id, ranking, after => cursor.after },
    )
    .with_header("Cache-Control", "private, no-store"))
}
