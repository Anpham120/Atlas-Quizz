use laravel::{abort, abort_with, db};
use serde::Serialize;

use crate::imports::QuestionInput;

#[derive(db::FromRow, Serialize)]
pub struct BankEntry {
    pub id: i64,
    pub version_id: i64,
    pub version_no: i32,
    pub content: String,
    pub explanation: Option<String>,
}

#[derive(db::FromRow, Serialize)]
pub struct StoredOption {
    pub position: i16,
    pub content: String,
    pub is_correct: bool,
}

#[derive(Serialize)]
pub struct QuestionPage {
    pub entries: Vec<BankEntry>,
    pub next: Option<i64>,
}

pub async fn list(search: &str, before: Option<i64>) -> laravel::Result<QuestionPage> {
    let search = search
        .trim()
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");
    let mut entries: Vec<BankEntry> = db::query!(
        "SELECT q.id, v.id AS version_id, v.version_no, v.content, v.explanation
         FROM questions q JOIN question_versions v ON v.id = q.current_version_id
         WHERE q.archived_at IS NULL AND ({before}::bigint IS NULL OR q.id < {before})
           AND v.content ILIKE ('%' || {search} || '%')
         ORDER BY q.id DESC LIMIT 21"
    )
    .select_as()
    .await?;
    let more = entries.len() > 20;
    entries.truncate(20);
    let next = more.then(|| entries.last().expect("A full page has entries").id);
    Ok(QuestionPage { entries, next })
}

pub async fn options(version: i64) -> laravel::Result<Vec<StoredOption>> {
    db::query!(
        "SELECT position, content, is_correct FROM question_options WHERE question_version_id = {version}
         ORDER BY position"
    )
    .select_as()
    .await
}

pub async fn archive(id: i64) -> laravel::Result<()> {
    let updated = db::query!(
        "UPDATE questions SET archived_at = COALESCE(archived_at, clock_timestamp())
         WHERE id = {id} AND current_version_id IS NOT NULL"
    )
    .update()
    .await?;
    if updated == 0 {
        return Err(abort(404));
    }
    Ok(())
}

pub async fn save(previous: Option<(i64, i64)>, mut question: QuestionInput) -> laravel::Result<(i64, i64)> {
    question.normalize();
    question.validate().map_err(|reason| abort_with(422, reason))?;
    db::transaction(async |_| {
        if let Some((id, expected)) = previous {
            let current = db::query!(
                "SELECT current_version_id FROM questions WHERE id = {id}
                 AND archived_at IS NULL FOR UPDATE"
            )
            .scalar::<Option<i64>>()
            .await?
            .flatten()
            .ok_or_else(|| abort(404))?;
            if current != expected {
                return Err(abort_with(409, "Câu hỏi đã có phiên bản mới. Hãy tải lại."));
            }
            let number = db::query!("SELECT MAX(version_no) + 1 FROM question_versions WHERE question_id = {id}")
                .scalar::<i32>()
                .await?
                .ok_or_else(|| abort(500))?;
            Ok((id, store_version(id, number, &question).await?))
        } else {
            create(&question).await
        }
    })
    .await
}

pub(super) async fn create(question: &QuestionInput) -> laravel::Result<(i64, i64)> {
    let id = db::query!("INSERT INTO questions DEFAULT VALUES RETURNING id")
        .scalar::<i64>()
        .await?
        .ok_or_else(|| abort(500))?;
    Ok((id, store_version(id, 1, question).await?))
}

async fn store_version(id: i64, number: i32, question: &QuestionInput) -> laravel::Result<i64> {
    let content = &question.content;
    let explanation = question.explanation.as_deref();
    let version = db::query!(
        "INSERT INTO question_versions (question_id, version_no, content, explanation)
         VALUES ({id}, {number}, {content}, {explanation}) RETURNING id"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| abort(500))?;
    for option in &question.options {
        let position = option.key.index() as i16 + 1;
        let content = &option.content;
        let correct = option.key == question.correct_option;
        db::query!(
            "INSERT INTO question_options (question_version_id, position, content, is_correct)
             VALUES ({version}, {position}, {content}, {correct})"
        )
        .insert()
        .await?;
    }
    db::query!("UPDATE question_versions SET sealed_at = clock_timestamp() WHERE id = {version}")
        .update()
        .await?;
    db::query!("UPDATE questions SET current_version_id = {version} WHERE id = {id}")
        .update()
        .await?;
    Ok(version)
}
