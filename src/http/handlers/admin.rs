use laravel::auth::Authenticated;
use laravel::db;
use laravel::inertia::{self, Page, props};
use serde::Serialize;

use crate::models::Teacher;

#[derive(db::FromRow, Serialize)]
struct Overview {
    questions: i64,
    pending: i64,
    published: i64,
    active: i64,
}

pub async fn index(Authenticated(teacher): Authenticated<Teacher>) -> laravel::Result<Page> {
    let overview: Overview = db::query!(
        "SELECT
            (SELECT count(*) FROM questions WHERE current_version_id IS NOT NULL AND archived_at IS NULL) AS questions,
            (SELECT count(*) FROM exam_versions WHERE status = 'pending_review') AS pending,
            (SELECT count(*) FROM exams WHERE published_version_id IS NOT NULL) AS published,
            (SELECT count(*) FROM exam_attempts WHERE status = 'in_progress' AND
                (expires_at IS NULL OR expires_at > statement_timestamp())) AS active"
    )
    .select_one_as()
    .await?
    .ok_or_else(|| laravel::abort_with(500, "Không thể đọc tổng quan"))?;

    Ok(
        inertia::render("Admin/Overview", props! { username => teacher.username, overview })
            .with_header("Cache-Control", "private, no-store"),
    )
}
