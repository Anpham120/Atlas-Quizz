use laravel::{abort, abort_with, db};
use serde::Serialize;

use super::identity;

#[derive(db::FromRow, Serialize)]
pub struct Version {
    pub id: i64,
    pub exam_id: i64,
    pub version_no: i32,
    pub title: String,
    pub description: Option<String>,
    pub duration_minutes: i32,
    pub feedback_mode: String,
    pub advance_seconds: i32,
    pub has_password: bool,
    pub status: String,
    pub rejection_reason: Option<String>,
    pub public_code: Option<String>,
    pub is_open: bool,
    pub is_current: bool,
}

#[derive(db::FromRow, Serialize)]
pub struct ExamQuestion {
    pub id: i64,
    pub version_id: i64,
    pub position: i32,
    pub content: String,
    pub explanation: Option<String>,
    pub bank_version_id: Option<i64>,
}

#[derive(db::FromRow, Serialize)]
pub struct PublicExam {
    pub id: i64,
    pub code: String,
    pub title: String,
    pub description: Option<String>,
    pub duration_minutes: i32,
    pub requires_password: bool,
    pub feedback_mode: String,
    pub is_open: bool,
    pub question_count: i64,
}

#[derive(Serialize)]
pub struct PublicPage {
    pub entries: Vec<PublicExam>,
    pub next: Option<i64>,
}

pub struct Settings {
    pub title: String,
    pub description: Option<String>,
    pub duration_minutes: i32,
    pub feedback_mode: String,
    pub advance_seconds: i32,
    pub password: PasswordChange,
}

pub enum PasswordChange {
    Keep,
    Clear,
    Set(String),
}

pub async fn list(before: Option<i64>) -> laravel::Result<Vec<Version>> {
    db::query!(
        "SELECT v.id, v.exam_id, v.version_no, v.title, v.description, v.duration_minutes, v.feedback_mode,
                v.advance_seconds, v.password_hash IS NOT NULL AS has_password, v.status, v.rejection_reason, e.public_code, e.is_open,
                COALESCE(e.published_version_id = v.id, false) AS is_current
         FROM exam_versions v JOIN exams e ON e.id = v.exam_id
         WHERE ({before}::bigint IS NULL OR v.id < {before}) ORDER BY v.id DESC LIMIT 21"
    )
    .select_as()
    .await
}

pub async fn version(id: i64) -> laravel::Result<Version> {
    db::query!(
        "SELECT v.id, v.exam_id, v.version_no, v.title, v.description, v.duration_minutes, v.feedback_mode,
                v.advance_seconds, v.password_hash IS NOT NULL AS has_password, v.status, v.rejection_reason, e.public_code, e.is_open,
                COALESCE(e.published_version_id = v.id, false) AS is_current
         FROM exam_versions v JOIN exams e ON e.id = v.exam_id WHERE v.id = {id}"
    )
    .select_one_as()
    .await?
    .ok_or_else(|| abort(404))
}

pub async fn items(id: i64, after: Option<i32>) -> laravel::Result<Vec<ExamQuestion>> {
    db::query!(
        "SELECT eq.id, qv.id AS version_id, eq.position, qv.content, qv.explanation,
                CASE WHEN q.archived_at IS NULL THEN q.current_version_id END AS bank_version_id
         FROM exam_questions eq JOIN question_versions qv ON qv.id = eq.question_version_id
         JOIN questions q ON q.id = qv.question_id
         WHERE eq.exam_version_id = {id} AND eq.position > COALESCE({after}::int, 0)
         ORDER BY eq.position LIMIT 21"
    )
    .select_as()
    .await
}

pub async fn save(id: i64, settings: Settings) -> laravel::Result<()> {
    let title = settings.title.trim();
    let description = settings
        .description
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty());
    if title.is_empty()
        || title.chars().count() > 160
        || title.contains('\0')
        || description.is_some_and(|value| value.len() > 64 * 1024 || value.contains('\0'))
        || settings.duration_minutes < 0
        || !matches!(settings.feedback_mode.as_str(), "instant" | "after_submit")
        || !(0..=30).contains(&settings.advance_seconds)
    {
        return Err(abort_with(422, "Cài đặt đề thi không hợp lệ."));
    }
    let (replace, hash) = match settings.password {
        PasswordChange::Keep => (false, None),
        PasswordChange::Clear => (true, None),
        PasswordChange::Set(password) if password.trim().is_empty() => (true, None),
        PasswordChange::Set(password) => (true, Some(identity::hash_password(password).await?)),
    };
    let minutes = settings.duration_minutes;
    let mode = settings.feedback_mode;
    let advance = settings.advance_seconds;
    db::transaction(async |_| {
        lock_editable(id).await?;
        db::query!(
            "UPDATE exam_versions SET title = {title}, description = {description}, duration_minutes = {minutes},
             feedback_mode = {mode}, advance_seconds = {advance}, password_hash = CASE WHEN {replace} THEN {hash} ELSE password_hash END
             WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    })
    .await
}

pub async fn swap(id: i64, item: i64, direction: i32) -> laravel::Result<()> {
    if ![-1, 1].contains(&direction) {
        return Err(abort(422));
    }
    db::transaction(async |_| {
        lock_editable(id).await?;
        let position = db::query!(
            "SELECT position FROM exam_questions WHERE exam_version_id = {id} AND exam_questions.id = {item}"
        )
        .scalar::<i32>()
        .await?
        .ok_or_else(|| abort(404))?;
        let neighbor = db::query!(
            "SELECT position FROM exam_questions
             WHERE exam_version_id = {id} AND ({direction} < 0 AND position < {position}
                 OR {direction} > 0 AND position > {position})
             ORDER BY CASE WHEN {direction} < 0 THEN -position ELSE position END LIMIT 1"
        )
        .scalar::<i32>()
        .await?
        .ok_or_else(|| abort_with(409, "Đã ở đầu hoặc cuối đề."))?;
        db::query!("SET CONSTRAINTS exam_questions_position_unique DEFERRED")
            .unprepared()
            .await?;
        db::query!(
            "UPDATE exam_questions SET position = CASE WHEN position = {position} THEN {neighbor} ELSE {position} END
             WHERE exam_version_id = {id} AND position IN ({position}, {neighbor})"
        )
        .update()
        .await?;
        Ok(())
    })
    .await
}

pub async fn update_item(id: i64, item: i64, use_current: bool) -> laravel::Result<()> {
    db::transaction(async |_| {
        lock_editable(id).await?;
        let affected = if use_current {
            db::query!(
                "UPDATE exam_questions eq SET question_version_id = q.current_version_id
                 FROM question_versions qv JOIN questions q ON q.id = qv.question_id
                 WHERE eq.id = {item} AND eq.exam_version_id = {id} AND qv.id = eq.question_version_id
                   AND q.archived_at IS NULL AND q.current_version_id IS NOT NULL"
            )
            .update()
            .await?
        } else {
            db::query!("DELETE FROM exam_questions WHERE exam_version_id = {id} AND exam_questions.id = {item}")
                .delete()
                .await?
        };
        if affected != 1 {
            return Err(abort(404));
        }
        Ok(())
    })
    .await
}

pub async fn reject(id: i64, teacher: i16, reason: &str) -> laravel::Result<()> {
    let reason = reason.trim();
    if reason.is_empty() || reason.chars().count() > 2000 || reason.contains('\0') {
        return Err(abort_with(422, "Cần lý do từ chối từ 1 đến 2.000 ký tự."));
    }
    db::transaction(async |_| {
        ensure_pending(id).await?;
        db::query!(
            "UPDATE exam_versions SET status = 'rejected', reviewed_at = clock_timestamp(),
             reviewed_by = {teacher}, rejection_reason = {reason} WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    })
    .await
}

pub async fn publish(id: i64, teacher: i16) -> laravel::Result<String> {
    db::transaction(async |_| {
        let exam = parent_id(id).await?;
        let current_code = lock_exam(exam).await?;
        ensure_pending(id).await?;
        let count = db::query!("SELECT count(*) FROM exam_questions WHERE exam_version_id = {id}")
            .scalar::<i64>()
            .await?
            .unwrap_or_default();
        if count == 0 {
            return Err(abort_with(422, "Cần ít nhất một câu hỏi để xuất bản."));
        }
        let missing = db::query!(
            "SELECT EXISTS (SELECT 1 FROM exam_questions eq JOIN exam_versions v ON v.id = eq.exam_version_id
             JOIN question_versions q ON q.id = eq.question_version_id WHERE v.id = {id}
               AND v.feedback_mode = 'instant' AND NULLIF(btrim(q.explanation), '') IS NULL)"
        )
        .scalar::<bool>()
        .await?
        .unwrap_or(true);
        if missing {
            return Err(abort_with(
                422,
                "Chế độ phản hồi tức thì cần giải thích cho mọi câu hỏi.",
            ));
        }
        let code = match current_code {
            Some(code) => code,
            None => reserve_code().await?,
        };
        db::query!(
            "UPDATE exam_versions SET status = 'published', reviewed_at = clock_timestamp(),
             reviewed_by = {teacher} WHERE id = {id}"
        )
        .update()
        .await?;
        db::query!(
            "UPDATE exams SET public_code = {code}, published_version_id = {id}, is_open = true WHERE exams.id = {exam}"
        )
        .update()
        .await?;
        Ok(code)
    })
    .await
}

pub async fn fork(id: i64) -> laravel::Result<i64> {
    db::transaction(async |_| {
        let exam = parent_id(id).await?;
        lock_exam(exam).await?;
        let new = db::query!(
            "INSERT INTO exam_versions (exam_id, version_no, title, description, duration_minutes, password_hash, feedback_mode, advance_seconds)
             SELECT v.exam_id, (SELECT max(version_no) + 1 FROM exam_versions WHERE exam_id = {exam}),
                    v.title, v.description, v.duration_minutes, v.password_hash, v.feedback_mode, v.advance_seconds
             FROM exam_versions v WHERE v.id = {id} AND v.status IN ('published', 'rejected') RETURNING exam_versions.id"
        ).scalar::<i64>().await?.ok_or_else(|| abort_with(409, "Chỉ tạo phiên bản từ đề đã xuất bản hoặc bị từ chối."))?;
        db::query!(
            "INSERT INTO exam_questions (exam_version_id, question_version_id, position)
             SELECT {new}, question_version_id, position FROM exam_questions WHERE exam_version_id = {id} ORDER BY position"
        ).insert().await?;
        Ok(new)
    }).await
}

pub async fn availability(exam: i64, open: bool) -> laravel::Result<()> {
    let count = db::query!("UPDATE exams SET is_open = {open} WHERE id = {exam} AND published_version_id IS NOT NULL")
        .update()
        .await?;
    if count == 0 {
        return Err(abort(404));
    }
    Ok(())
}

pub async fn public_list(search: &str, before: Option<i64>) -> laravel::Result<PublicPage> {
    let search = search
        .trim()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    let mut entries: Vec<PublicExam> = db::query!(
        "SELECT e.id, e.public_code AS code, v.title, NULL::text AS description, v.duration_minutes,
                v.password_hash IS NOT NULL AS requires_password, v.feedback_mode, e.is_open,
                (SELECT count(*) FROM exam_questions WHERE exam_version_id = v.id) AS question_count
         FROM exams e JOIN exam_versions v ON v.id = e.published_version_id
         WHERE e.is_open AND ({before}::bigint IS NULL OR e.id < {before}) AND v.title ILIKE ('%' || {search} || '%')
         ORDER BY e.id DESC LIMIT 21"
    )
    .select_as()
    .await?;
    let more = entries.len() > 20;
    entries.truncate(20);
    let next = if more { entries.last().map(|exam| exam.id) } else { None };
    Ok(PublicPage { entries, next })
}

pub async fn public_details(code: &str) -> laravel::Result<PublicExam> {
    db::query!(
        "SELECT e.id, e.public_code AS code, v.title, v.description, v.duration_minutes,
                v.password_hash IS NOT NULL AS requires_password, v.feedback_mode, e.is_open,
                (SELECT count(*) FROM exam_questions WHERE exam_version_id = v.id) AS question_count
         FROM exams e JOIN exam_versions v ON v.id = e.published_version_id WHERE e.public_code = {code}"
    )
    .select_one_as()
    .await?
    .ok_or_else(|| abort(404))
}

async fn reserve_code() -> laravel::Result<String> {
    const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
    for _ in 0..8 {
        let mut code = String::with_capacity(8);
        while code.len() < 8 {
            let mut bytes = [0; 16];
            getrandom::fill(&mut bytes).map_err(|_| abort(500))?;
            for byte in bytes.into_iter().filter(|&byte| byte < 248).take(8 - code.len()) {
                code.push(ALPHABET[usize::from(byte) % ALPHABET.len()] as char);
            }
        }
        db::query!("SELECT pg_advisory_xact_lock(hashtextextended({code}, 0))")
            .select_one()
            .await?;
        let used = db::query!("SELECT EXISTS(SELECT 1 FROM exams WHERE public_code = {code})")
            .scalar::<bool>()
            .await?
            .unwrap_or(true);
        if !used {
            return Ok(code);
        }
    }
    Err(abort(503))
}

async fn lock_exam(id: i64) -> laravel::Result<Option<String>> {
    db::query!("SELECT public_code FROM exams WHERE id = {id} FOR UPDATE")
        .scalar::<Option<String>>()
        .await?
        .ok_or_else(|| abort(404))
}

async fn parent_id(id: i64) -> laravel::Result<i64> {
    db::query!("SELECT exam_id FROM exam_versions WHERE id = {id}")
        .scalar()
        .await?
        .ok_or_else(|| abort(404))
}

async fn ensure_pending(id: i64) -> laravel::Result<()> {
    if lock_status(id).await? != "pending_review" {
        return Err(abort_with(409, "Đề cần ở hàng chờ duyệt."));
    }
    Ok(())
}

async fn lock_editable(id: i64) -> laravel::Result<()> {
    if !matches!(lock_status(id).await?.as_str(), "draft" | "pending_review") {
        return Err(abort_with(409, "Phiên bản đề đã chốt."));
    }
    Ok(())
}

async fn lock_status(id: i64) -> laravel::Result<String> {
    db::query!("SELECT status FROM exam_versions WHERE id = {id} FOR UPDATE")
        .scalar()
        .await?
        .ok_or_else(|| abort(404))
}
