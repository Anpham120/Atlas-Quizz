use std::sync::{Arc, LazyLock};

use argon2::password_hash::{PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng};
use argon2::{Algorithm, Argon2, PasswordHash};
use laravel::db;
use laravel::hash::Password;
use tokio::sync::Semaphore;

use crate::models::Teacher;

static PASSWORD_WORKERS: LazyLock<Arc<Semaphore>> = LazyLock::new(|| Arc::new(Semaphore::new(2)));

pub async fn bootstrap(username: &str, password: String) -> laravel::Result<bool> {
    let username = username.trim();
    if username.is_empty() || username.chars().count() > 120 {
        return Err(laravel::abort_with(500, "Tên đăng nhập phải có từ 1 đến 120 ký tự"));
    }
    let hash = hash_teacher_password(password).await?;

    let inserted = db::query!(
        "INSERT INTO admin_accounts (id, username, password_hash)
         VALUES (1, {username}, {hash}) ON CONFLICT (id) DO NOTHING RETURNING id"
    )
    .select_one()
    .await?;
    Ok(inserted.is_some())
}

pub async fn change_password(password: String) -> laravel::Result<bool> {
    let hash = hash_teacher_password(password).await?;
    let updated = db::query!("UPDATE admin_accounts SET password_hash = {hash} WHERE id = 1 RETURNING id")
        .select_one()
        .await?;
    Ok(updated.is_some())
}

pub async fn verify(username: &str, password: Password) -> laravel::Result<Option<Teacher>> {
    let Some(teacher) = Teacher::account().await? else {
        return Ok(None);
    };

    let valid = verify_password(password, teacher.password_hash.as_str().to_owned()).await?;
    Ok((valid && teacher.username == username.trim()).then_some(teacher))
}

async fn hash_teacher_password(password: String) -> laravel::Result<String> {
    if password.chars().count() < 12 || password.len() > 72 {
        return Err(laravel::abort_with(
            500,
            "Mật khẩu phải có ít nhất 12 ký tự và tối đa 72 byte",
        ));
    }
    hash_password(password).await
}

pub(super) async fn hash_password(password: String) -> laravel::Result<String> {
    let permit = password_slot()?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        Argon2::default()
            .hash_password(password.as_bytes(), &SaltString::generate(&mut OsRng))
            .map(|hash| hash.to_string())
    })
    .await
    .map_err(|_| laravel::abort_with(500, "Không thể tạo thông tin xác thực"))?
    .map_err(|_| laravel::abort_with(500, "Không thể tạo thông tin xác thực"))
}

pub(super) async fn verify_password(password: Password, hash: String) -> laravel::Result<bool> {
    let permit = password_slot()?;
    tokio::task::spawn_blocking(move || {
        let _permit = permit;
        PasswordHash::new(hash.as_str()).is_ok_and(|hash| {
            hash.algorithm == Algorithm::Argon2id.ident()
                && Argon2::default()
                    .verify_password(password.as_str().as_bytes(), &hash)
                    .is_ok()
        })
    })
    .await
    .map_err(|_| laravel::abort_with(500, "Không thể xác minh thông tin xác thực"))
}

fn password_slot() -> laravel::Result<tokio::sync::OwnedSemaphorePermit> {
    PASSWORD_WORKERS
        .clone()
        .try_acquire_owned()
        .map_err(|_| laravel::abort_with(503, "Vui lòng thử lại sau"))
}
