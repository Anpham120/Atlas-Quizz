use laravel::{abort, abort_with, db};
use serde::Serialize;
use sha2::{Digest, Sha256};

use super::questions;
use crate::{config::imports::ImportLimits, imports::QuestionInput};

#[derive(Clone, Copy)]
pub enum Source {
    Manual,
    Txt,
}

#[derive(Serialize)]
pub struct BatchReceipt {
    pub accepted_count: i32,
}

#[derive(db::FromRow)]
struct StoredReceipt {
    payload_hash: Vec<u8>,
    accepted_count: i32,
}

#[derive(db::FromRow, Serialize)]
pub struct DraftSummary {
    pub id: i64,
    pub title: String,
    pub status: String,
    pub question_count: i64,
}

pub async fn create(title: &str, source: Source) -> laravel::Result<i64> {
    let source = match source {
        Source::Manual => "manual",
        Source::Txt => "txt",
    };
    create_draft(title, source, None).await
}

pub async fn create_mcp(title: &str, connection: i64) -> laravel::Result<i64> {
    create_draft(title, "mcp", Some(connection)).await
}

async fn create_draft(title: &str, source: &str, connection: Option<i64>) -> laravel::Result<i64> {
    let title = title.trim();
    if title.is_empty() || title.chars().count() > 160 || title.contains('\0') {
        return Err(abort_with(422, "Tiêu đề phải có từ 1 đến 160 ký tự hợp lệ."));
    }
    db::transaction(async |_| {
        let exam = db::query!("INSERT INTO exams DEFAULT VALUES RETURNING id")
            .scalar::<i64>()
            .await?
            .ok_or_else(|| abort(500))?;
        db::query!(
            "INSERT INTO exam_versions (exam_id, version_no, title, source_type, mcp_connection_id)
             VALUES ({exam}, 1, {title}, {source}, {connection}) RETURNING id"
        )
        .scalar::<i64>()
        .await?
        .ok_or_else(|| abort(500))
    })
    .await
}

pub async fn add_batch(id: i64, key: &str, mut input: Vec<QuestionInput>) -> laravel::Result<BatchReceipt> {
    if !(1..=128).contains(&key.len()) || !key.bytes().all(|byte| byte.is_ascii_graphic()) {
        return Err(abort_with(422, "Khóa lô không hợp lệ."));
    }
    let limits = laravel::config().section::<ImportLimits>().safe();
    if !(1..=limits.batch_questions()).contains(&input.len()) {
        return Err(abort_with(
            422,
            format!("Mỗi lô cần từ 1 đến {} câu hỏi.", limits.batch_questions()),
        ));
    }
    let payload = serde_json::to_vec(&input).map_err(|_| abort(500))?;
    if payload.len() > limits.batch_bytes() {
        return Err(abort(413));
    }
    let digest = Sha256::digest(&payload).to_vec();
    for question in &mut input {
        question.normalize();
        question.validate().map_err(|reason| abort_with(422, reason))?;
    }

    db::transaction(async |_| {
        let status = lock_status(id).await?;
        let previous: Option<StoredReceipt> = db::query!(
            "SELECT payload_hash, accepted_count FROM import_batches
             WHERE exam_version_id = {id} AND idempotency_key = {key}"
        )
        .select_one_as()
        .await?;
        if let Some(previous) = previous {
            if previous.payload_hash != digest {
                return Err(abort_with(409, "Khóa lô đã được dùng với nội dung khác."));
            }
            return Ok(BatchReceipt {
                accepted_count: previous.accepted_count,
            });
        }
        if status != "draft" {
            return Err(abort_with(409, "Chỉ thêm lô vào bản nháp."));
        }
        let mut position = last_position(id).await?;
        for question in &input {
            let (_, version) = questions::create(question).await?;
            position = position.checked_add(1).ok_or_else(|| abort(500))?;
            attach(id, version, position).await?;
        }
        let accepted_count = input.len() as i32;
        db::query!(
            "INSERT INTO import_batches (exam_version_id, idempotency_key, payload_hash, accepted_count)
             VALUES ({id}, {key}, {digest}, {accepted_count})"
        )
        .insert()
        .await?;
        Ok(BatchReceipt { accepted_count })
    })
    .await
}

pub async fn add_from_bank(id: i64, version: i64) -> laravel::Result<()> {
    db::transaction(async |_| {
        if lock_status(id).await? != "draft" {
            return Err(abort_with(409, "Chỉ thêm câu hỏi vào bản nháp."));
        }
        let question = db::query!(
            "SELECT id FROM questions WHERE current_version_id = {version} AND archived_at IS NULL FOR SHARE"
        )
        .scalar::<i64>()
        .await?
        .ok_or_else(|| abort(404))?;
        let attached = db::query!(
            "SELECT eq.question_version_id FROM exam_questions eq
             JOIN question_versions qv ON qv.id = eq.question_version_id
             WHERE eq.exam_version_id = {id} AND qv.question_id = {question}"
        )
        .scalar::<i64>()
        .await?;
        if let Some(attached) = attached {
            return if attached == version {
                Ok(())
            } else {
                Err(abort_with(409, "Đề đã dùng phiên bản khác của câu hỏi này."))
            };
        }
        let position = last_position(id).await?.checked_add(1).ok_or_else(|| abort(500))?;
        attach(id, version, position).await
    })
    .await
}

pub async fn submit(id: i64) -> laravel::Result<()> {
    db::transaction(async |_| {
        match lock_status(id).await?.as_str() {
            "pending_review" => return Ok(()),
            "draft" => (),
            _ => return Err(abort_with(409, "Trạng thái hiện tại không cho phép gửi duyệt.")),
        }
        if last_position(id).await? == 0 {
            return Err(abort_with(422, "Cần ít nhất một câu hỏi để gửi duyệt."));
        }
        db::query!(
            "UPDATE exam_versions SET status = 'pending_review', submitted_at = clock_timestamp()
             WHERE id = {id}"
        )
        .update()
        .await?;
        Ok(())
    })
    .await
}

pub async fn queue(before: Option<i64>) -> laravel::Result<Vec<DraftSummary>> {
    db::query!(
        "SELECT v.id, v.title, v.status, (SELECT count(*) FROM exam_questions q WHERE q.exam_version_id = v.id) AS question_count
         FROM exam_versions v WHERE v.status = 'pending_review' AND ({before}::bigint IS NULL OR v.id < {before})
         ORDER BY v.id DESC LIMIT 21"
    ).select_as().await
}

async fn lock_status(id: i64) -> laravel::Result<String> {
    db::query!("SELECT status FROM exam_versions WHERE id = {id} FOR UPDATE")
        .scalar()
        .await?
        .ok_or_else(|| abort(404))
}

async fn last_position(id: i64) -> laravel::Result<i32> {
    db::query!("SELECT COALESCE(MAX(position), 0) FROM exam_questions WHERE exam_version_id = {id}")
        .scalar()
        .await?
        .ok_or_else(|| abort(500))
}

async fn attach(id: i64, version: i64, position: i32) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO exam_questions (exam_version_id, question_version_id, position)
         VALUES ({id}, {version}, {position})"
    )
    .insert()
    .await?;
    Ok(())
}
