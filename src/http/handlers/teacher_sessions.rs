use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page, props};
use laravel::prelude::*;
use laravel::validation::InvalidInput;

use crate::actions::identity;
use crate::models::Teacher;

#[laravel::auth::page(login)]
pub async fn create() -> Page {
    inertia::render("Admin/Login", props! {}).with_header("Cache-Control", "private, no-store")
}

#[laravel::input]
#[validate(anyone)]
pub struct Login {
    #[validate(required, max_length(120))]
    username: String,
    #[validate(required)]
    password: Password,
}

pub async fn store(auth: Auth<Teacher>, Valid(login): Valid<Login>) -> laravel::Result<Redirect> {
    let Some(teacher) = identity::verify(&login.username, login.password).await? else {
        return Err(InvalidInput::new()
            .with("username", "Tên đăng nhập hoặc mật khẩu không đúng.")
            .into());
    };
    auth.login(&teacher).await?;
    Ok(Redirect::to("/admin"))
}

pub async fn destroy(auth: Auth<Teacher>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();
    Ok(Redirect::to("/"))
}
