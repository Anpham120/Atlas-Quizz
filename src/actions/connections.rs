use laravel::{abort, abort_with, db};
use serde::Serialize;
use sha2::{Digest, Sha256};

#[derive(Clone, db::FromRow)]
pub struct Access {
    pub id: i64,
    pub allow_write: bool,
    pub allow_submit: bool,
}

#[derive(db::FromRow, Serialize)]
pub struct Connection {
    pub id: i64,
    pub label: String,
    pub active: bool,
    pub allow_write: bool,
    pub allow_submit: bool,
}

pub fn local_enabled() -> bool {
    let config = laravel::config();
    config.app.env.is_local() && config.section::<crate::config::atlas::Atlas>().local_mcp
}

pub async fn issue(teacher: i16, label: &str, write: bool, submit: bool) -> laravel::Result<(i64, String)> {
    if !local_enabled() {
        return Err(abort(404));
    }
    if label.trim().is_empty() || label.chars().count() > 120 || label.contains('\0') {
        return Err(abort_with(422, "Tên kết nối phải có từ 1 đến 120 ký tự hợp lệ."));
    }
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|_| abort(500))?;
    let token = format!("aqm_{}", hex::encode(bytes));
    let hash = Sha256::digest(token.as_bytes()).to_vec();
    let id = db::transaction(async |_| {
        let id = db::query!("INSERT INTO mcp_connections (admin_id, label) VALUES ({teacher}, {label}) RETURNING id")
            .scalar::<i64>()
            .await?
            .ok_or_else(|| abort(500))?;
        db::query!(
            "INSERT INTO mcp_credentials (connection_id, token_hash, allow_write, allow_submit, expires_at)
             VALUES ({id}, {hash}, {write}, {submit}, clock_timestamp() + INTERVAL '7 days')"
        )
        .insert()
        .await?;
        Ok(id)
    })
    .await?;
    Ok((id, token))
}

pub async fn list() -> laravel::Result<Vec<Connection>> {
    db::query!(
        "SELECT c.id, c.label, c.revoked_at IS NULL AND k.expires_at > statement_timestamp() AS active,
                k.allow_write, k.allow_submit
         FROM mcp_connections c JOIN mcp_credentials k ON k.connection_id = c.id ORDER BY c.id DESC LIMIT 100"
    )
    .select_as()
    .await
}

pub async fn revoke(id: i64, teacher: i16) -> laravel::Result<()> {
    let changed = db::query!(
        "UPDATE mcp_connections SET revoked_at = COALESCE(revoked_at, clock_timestamp()) WHERE id = {id} AND admin_id = {teacher}"
    ).update().await?;
    if changed == 0 {
        return Err(abort(404));
    }
    Ok(())
}

pub async fn authenticate(token: &str) -> laravel::Result<Access> {
    if token.len() != 68 || !token.starts_with("aqm_") {
        return Err(abort(401));
    }
    let hash = Sha256::digest(token.as_bytes()).to_vec();
    db::query!(
        "SELECT c.id, k.allow_write, k.allow_submit FROM mcp_credentials k JOIN mcp_connections c ON c.id = k.connection_id
         WHERE k.token_hash = {hash} AND c.revoked_at IS NULL AND k.expires_at > statement_timestamp()"
    ).select_one_as().await?.ok_or_else(|| abort(401))
}

pub async fn lock_active(id: i64) -> laravel::Result<()> {
    db::query!(
        "SELECT c.id FROM mcp_credentials k JOIN mcp_connections c ON c.id = k.connection_id
         WHERE c.id = {id} AND c.revoked_at IS NULL AND k.expires_at > statement_timestamp() FOR SHARE OF c"
    )
    .scalar::<i64>()
    .await?
    .ok_or_else(|| abort(401))?;
    Ok(())
}

pub async fn owns(id: i64, connection: i64) -> laravel::Result<()> {
    db::query!("SELECT id FROM exam_versions WHERE id = {id} AND mcp_connection_id = {connection}")
        .scalar::<i64>()
        .await?
        .ok_or_else(|| abort(404))?;
    Ok(())
}
