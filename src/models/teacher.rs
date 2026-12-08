use laravel::auth::{Authenticatable, UserProvider};
use laravel::db;
use laravel::hash::PasswordHash;

#[derive(Clone, db::FromRow)]
pub struct Teacher {
    id: i16,
    pub username: String,
    pub password_hash: PasswordHash,
}

impl Authenticatable for Teacher {
    type Id = i16;
    const LOGIN_FIELD: &'static str = "username";

    fn auth_id(&self) -> Self::Id {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        Some(&self.password_hash)
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

pub struct Teachers;

impl UserProvider for Teachers {
    type User = Teacher;

    async fn find(&self, id: &i16) -> laravel::Result<Option<Teacher>> {
        db::query!("SELECT id, username, password_hash FROM admin_accounts WHERE id = {id}")
            .select_one_as()
            .await
    }

    async fn find_for_login(&self, username: &str) -> laravel::Result<Option<Teacher>> {
        db::query!("SELECT id, username, password_hash FROM admin_accounts WHERE username = {username}")
            .select_one_as()
            .await
    }

    async fn update_password(&self, _teacher: &Teacher, _password: &PasswordHash) -> laravel::Result<()> {
        Err(laravel::abort_with(
            500,
            "Use the Atlas Quizz teacher credential workflow",
        ))
    }

    async fn update_remember_token(&self, _teacher: &Teacher, _token: &str) -> laravel::Result<()> {
        Ok(())
    }
}

impl Teacher {
    pub async fn account() -> laravel::Result<Option<Self>> {
        Teachers.find(&1).await
    }
}
