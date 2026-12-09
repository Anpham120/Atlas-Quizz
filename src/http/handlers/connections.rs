use laravel::auth::{Authenticatable, Authenticated};
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::actions::connections;
use crate::integrations::mcp::oauth::Resource;
use crate::models::Teacher;

#[laravel::input]
#[validate(authenticated)]
pub struct CreateConnection {
    #[validate(required, max_length(120))]
    label: String,
    allow_write: bool,
    allow_submit: bool,
    oauth_subject: Option<String>,
    oauth_client_id: Option<String>,
}

pub async fn index() -> laravel::Result<Page> {
    let oauth = Resource::configured().is_some();
    let enabled = oauth || connections::local_enabled();
    let entries = if enabled {
        connections::list().await?
    } else {
        Vec::new()
    };
    let config = laravel::config();
    let endpoint = format!("{}/mcp", config.app.url.trim_end_matches('/'));
    Ok(
        inertia::render("Admin/Connect", props! { entries, enabled, endpoint, oauth })
            .with_header("Cache-Control", "private, no-store"),
    )
}

pub async fn store(
    Authenticated(teacher): Authenticated<Teacher>,
    Valid(input): Valid<CreateConnection>,
) -> laravel::Result<Response> {
    if Resource::configured().is_some() {
        let id = connections::grant_oauth(
            teacher.auth_id(),
            &input.label,
            input.oauth_subject.as_deref().unwrap_or_default().trim(),
            input.oauth_client_id.as_deref().unwrap_or_default().trim(),
            input.allow_write,
            input.allow_submit,
        )
        .await?;
        return Ok(Json(json!({ "id": id }))
            .into_response()
            .with_header("Cache-Control", "private, no-store"));
    }
    let (id, token) =
        connections::issue(teacher.auth_id(), &input.label, input.allow_write, input.allow_submit).await?;
    Ok(Json(json!({ "id": id, "token": token }))
        .into_response()
        .with_header("Cache-Control", "private, no-store"))
}

pub async fn destroy(
    Authenticated(teacher): Authenticated<Teacher>,
    Params(id): Params<i64>,
) -> laravel::Result<Json<Value>> {
    connections::revoke(id, teacher.auth_id()).await?;
    Ok(Json(json!({ "revoked": true })))
}
