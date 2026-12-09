use laravel::{abort, abort_with, db};
use serde::{Deserialize, Serialize};

use super::attempts::digest_token;

#[derive(Deserialize, Serialize)]
pub struct Choice {
    pub id: i64,
    pub position: i16,
    pub content: String,
}

#[derive(Deserialize, Serialize)]
pub struct Feedback {
    pub is_correct: bool,
    pub correct_option_id: i64,
    pub explanation: Option<String>,
}

#[derive(db::FromRow, Serialize)]
pub struct ExamItem {
    pub id: i64,
    pub position: i32,
    pub content: String,
    #[db(json)]
    pub options: Vec<Choice>,
    pub selected_option_id: Option<i64>,
    pub revision: i64,
    pub confirmed: bool,
    #[db(json)]
    pub feedback: Option<Feedback>,
}

#[derive(Serialize)]
pub struct QuestionChunk {
    pub entries: Vec<ExamItem>,
    pub next: Option<i32>,
    pub total: i64,
}

#[derive(db::FromRow, Serialize)]
pub struct AnswerState {
    pub selected_option_id: Option<i64>,
    pub revision: i64,
    pub confirmed: bool,
}

#[derive(Serialize)]
pub struct SavedAnswer {
    pub answer: AnswerState,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feedback: Option<Feedback>,
}

#[derive(db::FromRow)]
struct LockedAttempt {
    version_id: i64,
    status: String,
    feedback_mode: String,
    expired: bool,
}

#[derive(db::FromRow)]
struct QuestionPage {
    version_id: i64,
    instant: bool,
    total: i64,
}

pub async fn list(id: i64, token: &str, after: Option<i32>) -> laravel::Result<QuestionChunk> {
    let token_hash = digest_token(token);
    let page: Option<QuestionPage> = db::query!(
        "SELECT a.exam_version_id AS version_id, v.feedback_mode = 'instant' AS instant,
                (SELECT count(*) FROM exam_questions q WHERE q.exam_version_id = a.exam_version_id) AS total
         FROM exam_attempts a JOIN exam_versions v ON v.id = a.exam_version_id
         WHERE a.id = {id} AND a.token_hash = {token_hash} AND a.status = 'in_progress'
           AND (a.expires_at IS NULL OR a.expires_at > statement_timestamp())"
    )
    .select_one_as()
    .await?;
    let Some(QuestionPage {
        version_id,
        instant,
        total,
    }) = page
    else {
        super::attempts::authorized_status(id, token).await?;
        return Err(abort_with(409, "Lượt thi đã kết thúc."));
    };
    let mut entries: Vec<ExamItem> = db::query!(
        "SELECT eq.id, eq.position, q.content, choices.options, aa.selected_option_id,
                COALESCE(aa.revision, 0) AS revision, aa.confirmed_at IS NOT NULL AS confirmed,
                CASE WHEN aa.confirmed_at IS NOT NULL AND {instant} THEN
                    (SELECT jsonb_build_object('is_correct', c.id = aa.selected_option_id,
                         'correct_option_id', c.id, 'explanation', q.explanation)
                     FROM question_options c WHERE c.question_version_id = q.id AND c.is_correct)
                END AS feedback
         FROM exam_questions eq
         JOIN question_versions q ON q.id = eq.question_version_id
         CROSS JOIN LATERAL (
             SELECT jsonb_agg(jsonb_build_object('id', o.id, 'position', o.position, 'content', o.content)
                              ORDER BY o.position) AS options
             FROM question_options o WHERE o.question_version_id = q.id
         ) choices
         LEFT JOIN attempt_answers aa ON aa.attempt_id = {id} AND aa.exam_question_id = eq.id
         WHERE eq.exam_version_id = {version_id} AND eq.position > COALESCE({after}::int, 0)
         ORDER BY eq.position LIMIT 31"
    )
    .select_as()
    .await?;
    let more = entries.len() > 30;
    entries.truncate(30);
    let next = if more {
        entries.last().map(|entry| entry.position)
    } else {
        None
    };
    Ok(QuestionChunk { entries, next, total })
}

pub async fn save(
    id: i64,
    token: &str,
    question: i64,
    selected: Option<i64>,
    revision: i64,
    confirm: bool,
) -> laravel::Result<SavedAnswer> {
    if revision <= 0 || (confirm && selected.is_none()) {
        return Err(abort_with(422, "Đáp án hoặc phiên bản lưu chưa hợp lệ."));
    }
    let token_hash = digest_token(token);
    if !confirm && let Some(answer) = saved_revision(id, &token_hash, question, selected, revision).await? {
        return Ok(SavedAnswer { answer, feedback: None });
    }

    let saved = db::transaction(async |_| {
        let attempt = lock(id, &token_hash).await?;
        if attempt.expired {
            expire(id).await?;
            return Ok(None);
        }
        if confirm && attempt.feedback_mode != "instant" {
            return Err(abort_with(409, "Phản hồi chỉ có sau khi nộp bài."));
        }
        let previous: Option<AnswerState> = db::query!(
            "SELECT selected_option_id, revision, confirmed_at IS NOT NULL AS confirmed
             FROM attempt_answers WHERE attempt_id = {id} AND exam_question_id = {question}"
        )
        .select_one_as()
        .await?;
        if let Some(previous) = previous {
            if previous.revision == revision
                && previous.selected_option_id == selected
                && (!confirm || previous.confirmed)
            {
                return Ok(Some(previous));
            }
            if previous.confirmed || previous.revision >= revision {
                return Err(abort_with(409, "Câu này đã khóa hoặc có lần lưu mới hơn."));
            }
        }
        if attempt.status != "in_progress" {
            return Ok(None);
        }
        let version = attempt.version_id;
        let write: laravel::Result<Option<AnswerState>> = db::transaction(async |_| {
            db::query!(
                "WITH written AS (
                     INSERT INTO attempt_answers (attempt_id, exam_question_id, selected_option_id, revision, confirmed_at)
                     SELECT {id}, eq.id, {selected}, {revision}, CASE WHEN {confirm} THEN clock_timestamp() END
                     FROM exam_questions eq WHERE eq.id = {question} AND eq.exam_version_id = {version}
                       AND ({selected}::bigint IS NULL OR EXISTS (
                         SELECT 1 FROM question_options o WHERE o.id = {selected} AND o.question_version_id = eq.question_version_id
                       ))
                     ON CONFLICT (attempt_id, exam_question_id) DO UPDATE SET
                       selected_option_id = EXCLUDED.selected_option_id, revision = EXCLUDED.revision,
                       confirmed_at = EXCLUDED.confirmed_at
                     RETURNING selected_option_id, revision, confirmed_at IS NOT NULL AS confirmed
                 ) UPDATE exam_attempts a SET last_seen_at = GREATEST(a.last_seen_at, clock_timestamp())
                 FROM written WHERE a.id = {id}
                 RETURNING written.selected_option_id, written.revision, written.confirmed"
            )
            .select_one_as()
            .await
        })
        .await;
        match write {
            Ok(Some(answer)) => Ok(Some(answer)),
            Ok(None) => Err(abort_with(422, "Câu hỏi hoặc lựa chọn không thuộc lượt thi.")),
            Err(error) => {
                if lock(id, &token_hash).await?.expired {
                    expire(id).await?;
                    return Ok(None);
                }
                Err(error)
            }
        }
    })
    .await?;
    let answer = saved.ok_or_else(|| abort_with(409, "Lượt thi đã kết thúc."))?;
    response(id, question, answer, confirm).await
}

pub async fn heartbeat(id: i64, token: &str) -> laravel::Result<()> {
    let token_hash = digest_token(token);
    db::transaction(async |_| {
        let attempt = lock(id, &token_hash).await?;
        if attempt.expired {
            expire(id).await?;
        } else if attempt.status == "in_progress" {
            touch(id).await?;
        }
        Ok(())
    })
    .await
}

pub async fn submit(id: i64, token: &str) -> laravel::Result<super::results::ResultSummary> {
    let token = digest_token(token);
    db::query!(
        "UPDATE exam_attempts SET status = 'submitted'
         WHERE id = {id} AND token_hash = {token} AND status = 'in_progress'"
    )
    .update()
    .await?;
    super::results::finalized_for_token(id, &token).await
}

pub async fn expire_due() -> laravel::Result<()> {
    db::query!(
        "WITH due AS (
             SELECT id FROM exam_attempts WHERE status = 'in_progress' AND expires_at <= statement_timestamp()
             ORDER BY expires_at, id LIMIT 128 FOR UPDATE SKIP LOCKED
         ) UPDATE exam_attempts a SET status = 'expired' FROM due WHERE a.id = due.id"
    )
    .update()
    .await?;
    Ok(())
}

async fn saved_revision(
    id: i64,
    token_hash: &[u8],
    question: i64,
    selected: Option<i64>,
    revision: i64,
) -> laravel::Result<Option<AnswerState>> {
    db::query!(
        "SELECT aa.selected_option_id, aa.revision, aa.confirmed_at IS NOT NULL AS confirmed
         FROM exam_attempts a JOIN attempt_answers aa ON aa.attempt_id = a.id
         WHERE a.id = {id} AND a.token_hash = {token_hash}
           AND aa.exam_question_id = {question} AND aa.revision = {revision}
           AND aa.selected_option_id IS NOT DISTINCT FROM {selected}
           AND (a.status <> 'in_progress' OR a.expires_at IS NULL OR a.expires_at > clock_timestamp())"
    )
    .select_one_as()
    .await
}

async fn lock(id: i64, token_hash: &[u8]) -> laravel::Result<LockedAttempt> {
    db::query!(
        "SELECT a.exam_version_id AS version_id, a.status, v.feedback_mode,
                COALESCE(a.expires_at <= clock_timestamp() AND a.status = 'in_progress', false) AS expired
         FROM exam_attempts a JOIN exam_versions v ON v.id = a.exam_version_id
         WHERE a.id = {id} AND a.token_hash = {token_hash} FOR UPDATE OF a"
    )
    .select_one_as()
    .await?
    .ok_or_else(|| abort(404))
}

async fn expire(id: i64) -> laravel::Result<()> {
    db::query!("UPDATE exam_attempts SET status = 'expired' WHERE exam_attempts.id = {id}")
        .update()
        .await?;
    Ok(())
}

async fn touch(id: i64) -> laravel::Result<()> {
    db::query!(
        "UPDATE exam_attempts SET last_seen_at = GREATEST(last_seen_at, clock_timestamp()) WHERE exam_attempts.id = {id}"
    ).update().await?;
    Ok(())
}

async fn response(id: i64, question: i64, answer: AnswerState, confirm: bool) -> laravel::Result<SavedAnswer> {
    let feedback = if confirm && answer.confirmed {
        #[derive(db::FromRow)]
        struct FeedbackRow {
            correct_option_id: i64,
            explanation: Option<String>,
        }
        let row: FeedbackRow = db::query!(
            "SELECT correct_option_id, explanation FROM v_attempt_question_review
             WHERE attempt_id = {id} AND exam_question_id = {question}"
        )
        .select_one_as()
        .await?
        .ok_or_else(|| abort(500))?;
        Some(Feedback {
            is_correct: answer.selected_option_id == Some(row.correct_option_id),
            correct_option_id: row.correct_option_id,
            explanation: row.explanation,
        })
    } else {
        None
    };
    Ok(SavedAnswer { answer, feedback })
}
