use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::actions::{exams, results};

#[laravel::query]
pub struct DashboardFilters {
    version: Option<i64>,
}

#[laravel::query]
pub struct Cursor {
    before: Option<i64>,
    after: Option<i64>,
    finalized: Option<bool>,
}

#[laravel::query]
pub struct ReviewQuery {
    pub filter: Option<results::ReviewFilter>,
    pub after: Option<i32>,
}

pub async fn dashboard(Params(exam): Params<i64>, Query(filters): Query<DashboardFilters>) -> laravel::Result<Page> {
    let versions: Vec<VersionOption> = laravel::db::query!(
        "SELECT v.id, v.version_no, v.title FROM exam_versions v
         WHERE v.exam_id = {exam} AND v.status = 'published' ORDER BY v.version_no DESC LIMIT 50"
    )
    .select_as()
    .await?;
    let version = filters
        .version
        .or_else(|| versions.first().map(|row| row.id))
        .ok_or_else(|| laravel::abort(404))?;
    let selected = exams::version(version).await?;
    if selected.exam_id != exam || selected.status != "published" {
        return Err(laravel::abort(404));
    }
    let first = results::monitoring(version, None, false).await?;
    Ok(inertia::render(
        "Admin/Results",
        props! { exam, version, versions, title => selected.title, first },
    )
    .with_header("Cache-Control", "private, no-store"))
}

#[derive(laravel::db::FromRow, serde::Serialize)]
struct VersionOption {
    id: i64,
    version_no: i32,
    title: String,
}

pub async fn attempts(
    Params(version): Params<i64>,
    Query(cursor): Query<Cursor>,
) -> laravel::Result<Json<results::CursorPage<results::MonitoringRow, i64>>> {
    Ok(Json(
        results::monitoring(version, cursor.before, cursor.finalized.unwrap_or(false)).await?,
    ))
}

pub async fn leaderboard(
    Params(version): Params<i64>,
    Query(cursor): Query<Cursor>,
) -> laravel::Result<Json<results::CursorPage<results::LeaderboardRow, i64>>> {
    Ok(Json(results::leaderboard(version, cursor.after).await?))
}

pub async fn review(
    Params(id): Params<i64>,
    Query(query): Query<ReviewQuery>,
) -> laravel::Result<Json<results::CursorPage<results::ReviewItem, i32>>> {
    results::finalized(id).await?;
    Ok(Json(
        results::review(id, query.filter.unwrap_or_default(), query.after).await?,
    ))
}

pub async fn show(Params(id): Params<i64>) -> laravel::Result<Page> {
    let summary = results::finalized(id).await?;
    let details = results::review(id, results::ReviewFilter::All, None).await?;
    Ok(
        inertia::render("Exam/Result", props! { summary, details, teacher => true })
            .with_header("Cache-Control", "private, no-store"),
    )
}
