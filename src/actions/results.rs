use laravel::{abort, abort_with, db};
use serde::Serialize;

#[derive(db::FromRow, Serialize)]
pub struct ResultSummary {
    pub attempt_id: i64,
    #[serde(skip)]
    exam_version_id: i64,
    pub correct_count: i64,
    pub incorrect_count: i64,
    pub unanswered_count: i64,
    pub total_questions: i64,
    pub score: String,
    pub elapsed_seconds: i64,
    pub status: String,
}

pub async fn summary(id: i64, token: &str) -> laravel::Result<ResultSummary> {
    let status = super::attempts::authorized_status(id, token).await?;
    if status.status == "in_progress" {
        return Err(abort_with(409, "Kết quả chưa sẵn sàng."));
    }
    finalized(id).await
}

#[derive(Clone, Copy, Default, serde::Deserialize, serde::Serialize, laravel::prelude::Enum)]
#[serde(rename_all = "snake_case")]
pub enum ReviewFilter {
    #[default]
    All,
    Correct,
    Incorrect,
    Unanswered,
}

#[derive(db::FromRow, Serialize)]
pub struct ReviewItem {
    pub position: i32,
    pub content: String,
    pub explanation: Option<String>,
    pub selected_option_id: Option<i64>,
    pub correct_option_id: i64,
    pub answer_status: String,
    #[db(json)]
    pub options: Vec<super::answers::Choice>,
}

#[derive(db::FromRow, Serialize)]
pub struct MonitoringRow {
    pub attempt_id: i64,
    pub participant_name: String,
    pub status: String,
    pub possibly_disconnected: bool,
    pub answered: i64,
    pub total: i64,
    pub elapsed_seconds: i64,
    pub score: Option<String>,
}

#[derive(db::FromRow, Serialize)]
pub struct LeaderboardRow {
    pub attempt_id: i64,
    pub participant_name: String,
    pub rank: i64,
    pub correct_count: i64,
    pub total_questions: i64,
    pub elapsed_seconds: i64,
    pub score: String,
}

#[derive(Serialize)]
pub struct ParticipantRank {
    pub rank: i64,
    pub elapsed_seconds: i64,
    pub score: String,
    pub is_viewer: bool,
}

impl LeaderboardRow {
    fn for_participant(self, attempt_id: i64) -> ParticipantRank {
        ParticipantRank {
            rank: self.rank,
            elapsed_seconds: self.elapsed_seconds,
            score: self.score,
            is_viewer: self.attempt_id == attempt_id,
        }
    }
}

#[derive(Serialize)]
pub struct CursorPage<T, C> {
    pub entries: Vec<T>,
    pub next: Option<C>,
}

pub async fn finalized(id: i64) -> laravel::Result<ResultSummary> {
    result_for(id, None).await
}

pub(super) async fn finalized_for_token(id: i64, token: &[u8]) -> laravel::Result<ResultSummary> {
    result_for(id, Some(token)).await
}

async fn result_for(id: i64, token: Option<&[u8]>) -> laravel::Result<ResultSummary> {
    db::query!(
        "SELECT r.attempt_id, r.exam_version_id, r.correct_count, r.incorrect_count, r.unanswered_count, r.total_questions,
                r.score_10::text AS score, r.elapsed_seconds, r.status
         FROM v_attempt_results r JOIN exam_attempts a ON a.id = r.attempt_id
         WHERE r.attempt_id = {id} AND ({token}::bytea IS NULL OR a.token_hash = {token})"
    )
    .select_one_as()
    .await?
    .ok_or_else(|| abort(404))
}

pub async fn review(id: i64, filter: ReviewFilter, after: Option<i32>) -> laravel::Result<CursorPage<ReviewItem, i32>> {
    let label = match filter {
        ReviewFilter::All => None,
        ReviewFilter::Correct => Some("correct"),
        ReviewFilter::Incorrect => Some("incorrect"),
        ReviewFilter::Unanswered => Some("unanswered"),
    };
    let items = db::query!(
        "SELECT r.position, r.content, r.explanation, r.selected_option_id, r.correct_option_id, r.answer_status,
                (SELECT jsonb_agg(jsonb_build_object('id', o.id, 'position', o.position, 'content', o.content) ORDER BY o.position)
                 FROM question_options o WHERE o.question_version_id = r.question_version_id) AS options
         FROM v_attempt_question_review r JOIN exam_attempts a ON a.id = r.attempt_id
         WHERE r.attempt_id = {id} AND a.status IN ('submitted', 'expired')
           AND ({label}::text IS NULL OR r.answer_status = {label})
           AND r.position > COALESCE({after}::int, 0)
         ORDER BY r.position LIMIT 21"
    ).select_as().await?;
    Ok(cursor_page(items, |item: &ReviewItem| item.position))
}

pub async fn monitoring(
    version: i64,
    before: Option<i64>,
    finalized_only: bool,
) -> laravel::Result<CursorPage<MonitoringRow, i64>> {
    let rows = db::query!(
        "SELECT a.id AS attempt_id, a.participant_name, a.status,
                a.status = 'in_progress' AND a.last_seen_at < statement_timestamp() - INTERVAL '75 seconds' AS possibly_disconnected,
                (SELECT count(*) FROM attempt_answers aa WHERE aa.attempt_id = a.id AND aa.selected_option_id IS NOT NULL) AS answered,
                (SELECT count(*) FROM exam_questions q WHERE q.exam_version_id = {version}) AS total,
                floor(extract(epoch FROM (COALESCE(a.finished_at, statement_timestamp()) - a.started_at)))::bigint AS elapsed_seconds,
                (SELECT r.score_10::text FROM v_attempt_results r
                 WHERE r.exam_version_id = {version} AND r.attempt_id = a.id) AS score
         FROM exam_attempts a WHERE a.exam_version_id = {version} AND ({before}::bigint IS NULL OR a.id < {before})
           AND (NOT {finalized_only} OR a.status IN ('submitted','expired'))
         ORDER BY a.id DESC LIMIT 21"
    ).select_as().await?;
    Ok(cursor_page(rows, |row: &MonitoringRow| row.attempt_id))
}

pub async fn leaderboard(version: i64, after: Option<i64>) -> laravel::Result<CursorPage<LeaderboardRow, i64>> {
    let rows = ranked_rows(version, after, 21).await?;
    Ok(cursor_page(rows, |row: &LeaderboardRow| row.attempt_id))
}

pub async fn leaderboard_preview(summary: &ResultSummary) -> laravel::Result<Vec<ParticipantRank>> {
    Ok(ranked_rows(summary.exam_version_id, None, 3)
        .await?
        .into_iter()
        .map(|row| row.for_participant(summary.attempt_id))
        .collect())
}

pub async fn participant_leaderboard(
    summary: &ResultSummary,
    after: Option<i64>,
) -> laravel::Result<CursorPage<ParticipantRank, i64>> {
    let page = leaderboard(summary.exam_version_id, after).await?;
    Ok(CursorPage {
        entries: page
            .entries
            .into_iter()
            .map(|row| row.for_participant(summary.attempt_id))
            .collect(),
        next: page.next,
    })
}

async fn ranked_rows(version: i64, after: Option<i64>, limit: i64) -> laravel::Result<Vec<LeaderboardRow>> {
    db::query!(
        "WITH ranked AS MATERIALIZED (SELECT * FROM v_exam_leaderboard WHERE exam_version_id = {version})
         SELECT r.attempt_id, r.participant_name, r.rank, r.correct_count, r.total_questions,
                r.elapsed_seconds, r.score_10::text AS score
         FROM ranked r WHERE {after}::bigint IS NULL OR (r.rank, r.attempt_id) >
           (SELECT anchor.rank, anchor.attempt_id FROM ranked anchor WHERE anchor.attempt_id = {after})
         ORDER BY r.rank, r.attempt_id LIMIT {limit}"
    )
    .select_as()
    .await
}

fn cursor_page<T, C>(mut entries: Vec<T>, cursor: impl FnOnce(&T) -> C) -> CursorPage<T, C> {
    let more = entries.len() > 20;
    entries.truncate(20);
    let next = if more { entries.last().map(cursor) } else { None };
    CursorPage { entries, next }
}
