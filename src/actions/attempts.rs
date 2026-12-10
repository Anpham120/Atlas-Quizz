use hmac::{Hmac, KeyInit, Mac};
use laravel::{abort, abort_with, db, hash::Password};
use serde::Serialize;
use sha2::{Digest, Sha256};

use super::identity;

const ATTEMPT_COOKIE_PREFIX: &str = "atlas_attempt_";

#[derive(db::FromRow)]
struct JoinExam {
    exam_id: i64,
    version_id: i64,
    is_open: bool,
    password_hash: Option<String>,
}

#[derive(db::FromRow)]
struct JoinReceipt {
    attempt_id: i64,
    payload_hash: Vec<u8>,
}

#[derive(db::FromRow, Serialize)]
pub struct AttemptStatus {
    pub id: i64,
    pub title: String,
    pub status: String,
    pub feedback_mode: String,
    pub advance_seconds: i32,
    pub server_now: i64,
    pub started_at: i64,
    pub answered_count: i64,
    pub expires_at: Option<i64>,
}

#[derive(db::FromRow, Serialize)]
pub struct ResumeAttempt {
    pub id: i64,
    pub in_progress: bool,
}

pub async fn resume_for_exam(exam_id: i64, credentials: Vec<(i64, String)>) -> laravel::Result<Option<ResumeAttempt>> {
    if credentials.is_empty() {
        return Ok(None);
    }
    let (ids, token_hashes): (Vec<_>, Vec<_>) = credentials
        .into_iter()
        .map(|(id, token)| (id, digest_token(&token)))
        .unzip();
    db::query!(
        "SELECT a.id, a.status = 'in_progress'
                AND (a.expires_at IS NULL OR a.expires_at > statement_timestamp()) AS in_progress
         FROM unnest(ARRAY[{...ids}]::bigint[], ARRAY[{...token_hashes}]::bytea[]) AS c(attempt_id, token_hash)
         JOIN exam_attempts a ON a.id = c.attempt_id AND a.token_hash = c.token_hash
         JOIN exam_versions v ON v.id = a.exam_version_id
         WHERE v.exam_id = {exam_id}
         ORDER BY in_progress DESC, a.id DESC LIMIT 1"
    )
    .select_one_as()
    .await
}

pub async fn join(
    code: &str,
    nonce: &str,
    name: &str,
    password: Option<Password>,
    ip: std::net::IpAddr,
) -> laravel::Result<(AttemptStatus, String)> {
    let name = name.trim();
    if !(1..=120).contains(&name.chars().count()) || name.contains('\0') {
        return Err(abort_with(422, "Tên hiển thị phải có từ 1 đến 120 ký tự."));
    }
    let mut nonce_bytes = [0_u8; 32];
    hex::decode_to_slice(nonce, &mut nonce_bytes).map_err(|_| abort_with(422, "Thiếu khóa bắt đầu làm bài hợp lệ."))?;
    let candidate: JoinExam = db::query!(
        "SELECT e.id AS exam_id, v.id AS version_id, e.is_open, v.password_hash
         FROM exams e JOIN exam_versions v ON v.id = e.published_version_id WHERE e.public_code = {code}"
    )
    .select_one_as()
    .await?
    .ok_or_else(|| abort(404))?;
    let exam = candidate.exam_id;
    let secret = laravel::config().app.key.clone().ok_or_else(|| abort(500))?;
    let nonce_hash = Sha256::digest(nonce_bytes).to_vec();
    let payload_bytes = serde_json::to_vec(&(name, password.as_ref().map(Password::as_str))).map_err(|_| abort(500))?;
    let payload_hash = sign(&secret, b"atlas-join-payload-v1", exam, &nonce_bytes, &payload_bytes)?;
    let token = hex::encode(sign(&secret, b"atlas-attempt-v1", exam, &nonce_bytes, &[])?);
    let token_hash = digest_token(&token);
    if let Some(receipt) = receipt(exam, &nonce_hash).await? {
        return check_receipt(receipt, &payload_hash, token).await;
    }
    if !candidate.is_open {
        return Err(abort_with(409, "Đề thi đã đóng."));
    }
    if let Some(hash) = candidate.password_hash {
        let key = format!("atlas-exam-password:{exam}:{ip}");
        let quota = laravel::rate_limit::Limit::per_minute(12);
        laravel::rate_limit::check(&key, quota).await??;
        let password = password.ok_or_else(|| abort_with(422, "Mật khẩu đề thi không đúng."))?;
        if !identity::verify_password(password, hash).await? {
            laravel::rate_limit::hit(&key, quota).await?;
            return Err(abort_with(422, "Mật khẩu đề thi không đúng."));
        }
    }

    let attempt = db::transaction(async |_| {
        let lock = i64::from_be_bytes(nonce_hash[..8].try_into().expect("SHA-256 has 32 bytes"));
        db::query!("SELECT pg_advisory_xact_lock({lock})").select_one().await?;
        if let Some(prior) = receipt(exam, &nonce_hash).await? {
            let id = verify_replay(prior, &payload_hash)?;
            return authorized_status(id, &token).await;
        }
        let active = db::query!("SELECT published_version_id FROM exams WHERE id = {exam} AND is_open FOR SHARE")
            .scalar::<Option<i64>>()
            .await?
            .flatten();
        let version = candidate.version_id;
        if active != Some(version) {
            return Err(abort_with(409, "Đề đã thay đổi. Hãy tải lại trang."));
        }
        db::query!(
            "WITH started AS (
                 INSERT INTO exam_attempts (exam_version_id, participant_name, token_hash)
                 VALUES ({version}, {name}, {token_hash})
                 RETURNING id, exam_version_id, status, started_at, expires_at
             ), recorded AS (
                 INSERT INTO join_receipts (exam_id, nonce_hash, payload_hash, attempt_id)
                 SELECT {exam}, {nonce_hash}, {payload_hash}, id FROM started
                 RETURNING attempt_id
             )
             SELECT a.id, v.title, a.status, v.feedback_mode, v.advance_seconds,
                    (extract(epoch FROM clock_timestamp()) * 1000)::bigint AS server_now,
                    (extract(epoch FROM a.started_at) * 1000)::bigint AS started_at,
                    0::bigint AS answered_count,
                    (extract(epoch FROM a.expires_at) * 1000)::bigint AS expires_at
             FROM started a JOIN recorded r ON r.attempt_id = a.id JOIN exam_versions v ON v.id = a.exam_version_id"
        )
        .select_one_as()
        .await?
        .ok_or_else(|| abort(500))
    })
    .await?;
    Ok((attempt, token))
}

pub fn cookie_name(id: i64) -> String {
    format!("{ATTEMPT_COOKIE_PREFIX}{id}")
}

pub fn cookie_attempt_id(name: &str) -> Option<i64> {
    let id = name.strip_prefix(ATTEMPT_COOKIE_PREFIX)?.parse().ok()?;
    (id > 0).then_some(id)
}

pub async fn authorized_status(id: i64, token: &str) -> laravel::Result<AttemptStatus> {
    let token_hash = digest_token(token);
    db::query!(
        "UPDATE exam_attempts SET status = 'expired' WHERE id = {id} AND token_hash = {token_hash}
           AND status = 'in_progress' AND expires_at <= statement_timestamp()"
    )
    .update()
    .await?;
    db::query!(
        "SELECT a.id, v.title, a.status, v.feedback_mode, v.advance_seconds,
                (extract(epoch FROM clock_timestamp()) * 1000)::bigint AS server_now,
                (extract(epoch FROM a.started_at) * 1000)::bigint AS started_at,
                (SELECT count(*) FROM attempt_answers aa WHERE aa.attempt_id = a.id AND aa.selected_option_id IS NOT NULL)
                    AS answered_count,
                (extract(epoch FROM a.expires_at) * 1000)::bigint AS expires_at
         FROM exam_attempts a JOIN exam_versions v ON v.id = a.exam_version_id
         WHERE a.id = {id} AND a.token_hash = {token_hash}"
    )
    .select_one_as()
    .await?
    .ok_or_else(|| abort(404))
}

pub(super) fn digest_token(token: &str) -> Vec<u8> {
    Sha256::digest(token.as_bytes()).to_vec()
}

async fn receipt(exam: i64, nonce_hash: &[u8]) -> laravel::Result<Option<JoinReceipt>> {
    db::query!(
        "SELECT attempt_id, payload_hash FROM join_receipts WHERE exam_id = {exam} AND nonce_hash = {nonce_hash}"
    )
    .select_one_as()
    .await
}

async fn check_receipt(
    receipt: JoinReceipt,
    payload: &[u8],
    token: String,
) -> laravel::Result<(AttemptStatus, String)> {
    let id = verify_replay(receipt, payload)?;
    Ok((authorized_status(id, &token).await?, token))
}

fn verify_replay(receipt: JoinReceipt, payload: &[u8]) -> laravel::Result<i64> {
    if receipt.payload_hash != payload {
        return Err(abort_with(409, "Khóa bắt đầu đã dùng với thông tin khác."));
    }
    Ok(receipt.attempt_id)
}

fn sign(secret: &str, domain: &[u8], exam: i64, nonce: &[u8; 32], payload: &[u8]) -> laravel::Result<[u8; 32]> {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).map_err(|_| abort(500))?;
    mac.update(domain);
    mac.update(&exam.to_be_bytes());
    mac.update(nonce);
    mac.update(payload);
    Ok(mac.finalize().into_bytes().into())
}
