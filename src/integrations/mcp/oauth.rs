use std::sync::OnceLock;

use laravel::axum::http::Uri;
use laravel::http::client::{Client, reqwest};
use laravel::prelude::*;
use serde::Deserialize;
use tokio::sync::Semaphore;

use crate::actions::connections::{self, Access};
use crate::config::atlas::Atlas;

pub const READ: &str = "drafts:read";
pub const WRITE: &str = "drafts:write";
pub const SUBMIT: &str = "drafts:submit";
pub const SCOPES: [&str; 3] = [READ, WRITE, SUBMIT];
pub const METADATA_PATH: &str = "/.well-known/oauth-protected-resource/mcp";

static HTTP: OnceLock<Client> = OnceLock::new();
static INTROSPECTION_LIMIT: Semaphore = Semaphore::const_new(8);

pub struct Resource {
    pub origin: String,
    pub authority: String,
    pub url: String,
    pub issuer: String,
    introspection: String,
    secret: String,
}

impl Resource {
    pub fn configured() -> Option<Self> {
        let config = laravel::config();
        let settings = config.section::<Atlas>();
        let origin = config.app.url.trim_end_matches('/');
        let uri = https_url(origin)?;
        let issuer = settings.mcp_oauth_issuer.trim_end_matches('/');
        let issuer_uri = https_url(issuer)?;
        let introspection = https_url(&settings.mcp_introspection_url)?;
        if uri.path() != "/"
            || issuer_uri.authority() != introspection.authority()
            || settings.mcp_introspection_secret.is_empty()
        {
            return None;
        }

        Some(Self {
            origin: origin.to_owned(),
            authority: uri.authority()?.to_string(),
            url: format!("{origin}/mcp"),
            issuer: issuer.to_owned(),
            introspection: settings.mcp_introspection_url.clone(),
            secret: settings.mcp_introspection_secret.clone(),
        })
    }

    pub async fn authenticate(&self, token: &str) -> laravel::Result<Access> {
        if token.len() > 8192 || token.starts_with("aqm_") {
            return Err(laravel::abort(401));
        }
        let slot = INTROSPECTION_LIMIT.try_acquire().map_err(|_| laravel::abort(503))?;
        let http = HTTP.get_or_init(|| {
            Client::new()
                .timeout(5.seconds())
                .configure_transport(|transport| transport.redirect(reqwest::redirect::Policy::none()).no_proxy())
        });
        let response = http
            .post(&self.introspection)
            .form([
                ("token", token),
                ("token_type_hint", "access_token"),
                ("client_id", &self.url),
                ("client_secret", &self.secret),
            ])
            .await
            .map_err(|error| {
                tracing::warn!(timeout = error.is_timeout(), "Atlas Connect issuer request failed");
                laravel::abort(503)
            })?;
        drop(slot);
        if !response.successful() {
            tracing::warn!(status = %response.status(), "Atlas Connect issuer rejected introspection");
            return Err(laravel::abort(503));
        }
        let token: Introspection = response.json().map_err(|_| laravel::abort(503))?;
        if !token.valid_for(&self.issuer, &self.url, laravel::now().timestamp().as_second()) {
            return Err(laravel::abort(401));
        }
        let has_scope = |scope| token.scope.split_ascii_whitespace().any(|value| value == scope);
        if !has_scope(READ) {
            return Err(laravel::abort(403));
        }
        let mut access = connections::authenticate_oauth(&token.sub, &token.client_id).await?;
        access.allow_write &= has_scope(WRITE);
        access.allow_submit &= has_scope(SUBMIT);
        Ok(access)
    }
}

#[derive(Deserialize)]
struct Introspection {
    active: bool,
    #[serde(default)]
    iss: String,
    #[serde(default)]
    aud: Option<Audience>,
    #[serde(default)]
    exp: i64,
    #[serde(default)]
    sub: String,
    #[serde(default)]
    client_id: String,
    #[serde(default)]
    scope: String,
    #[serde(default)]
    token_type: String,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Audience {
    One(String),
    Many(Vec<String>),
}

impl Introspection {
    fn valid_for(&self, issuer: &str, resource: &str, now: i64) -> bool {
        let audience_matches = match &self.aud {
            Some(Audience::One(value)) => value == resource,
            Some(Audience::Many(values)) => values.iter().any(|value| value == resource),
            None => false,
        };
        self.active
            && self.iss == issuer
            && audience_matches
            && self.exp > now
            && !self.sub.is_empty()
            && !self.client_id.is_empty()
            && self.token_type.eq_ignore_ascii_case("bearer")
    }
}

fn https_url(value: &str) -> Option<Uri> {
    let url: Uri = value.parse().ok()?;
    (url.scheme_str() == Some("https") && !url.authority()?.as_str().contains('@') && url.query().is_none())
        .then_some(url)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::Introspection;

    #[test]
    fn introspection_requires_an_active_access_token_for_atlas() {
        let issuer = "https://identity.example.test/realms/atlas-connect";
        let resource = "https://atlas.example.test/mcp";
        let token = json!({
            "active": true, "iss": issuer, "aud": [resource], "exp": 2,
            "sub": "teacher-agent", "client_id": "registered-client", "token_type": "Bearer",
        });
        let valid: Introspection = serde_json::from_value(token.clone()).unwrap();
        assert!(valid.valid_for(issuer, resource, 1));
        assert!(!valid.valid_for(issuer, resource, 2));
        assert!(!valid.valid_for(issuer, "https://other.example.test/mcp", 1));
        assert!(!valid.valid_for("https://other.example.test/issuer", resource, 1));

        for (field, value) in [
            ("active", json!(false)),
            ("token_type", json!("Refresh")),
            ("sub", json!("")),
        ] {
            let mut invalid = token.clone();
            invalid[field] = value;
            let invalid: Introspection = serde_json::from_value(invalid).unwrap();
            assert!(!invalid.valid_for(issuer, resource, 1));
        }
    }
}
