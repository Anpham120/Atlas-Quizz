pub mod oauth;
mod tools;

use std::sync::OnceLock;

use laravel::axum::{body::Body, http::header};
use laravel::context::Context;
use laravel::prelude::*;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
};
use serde_json::json;
use tower::ServiceExt;

use crate::actions::connections::{self, Access};
use tools::AtlasTools;

type Service = StreamableHttpService<AtlasTools, NeverSessionManager>;
static LOCAL_SERVICE: OnceLock<Service> = OnceLock::new();
static REMOTE_SERVICE: OnceLock<Service> = OnceLock::new();

#[derive(Clone)]
struct ToolSession {
    access: Access,
    context: Context,
}

pub async fn handle(request: Request) -> laravel::Result<Response> {
    let remote = oauth::Resource::configured();
    if remote.is_none() && (!connections::local_enabled() || !request.ip().is_loopback()) {
        return Err(laravel::abort(404));
    }
    let token = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split_once(' '))
        .filter(|(scheme, token)| scheme.eq_ignore_ascii_case("Bearer") && !token.is_empty())
        .map(|(_, token)| token);
    let Some(token) = token else {
        return Ok(challenge(remote.as_ref(), StatusCode::UNAUTHORIZED));
    };
    let access = match &remote {
        Some(resource) => resource.authenticate(token).await,
        None => connections::authenticate(token).await,
    };
    let access = match access {
        Ok(access) => access,
        Err(error) if matches!(error.status(), StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN) => {
            return Ok(challenge(remote.as_ref(), error.status()));
        }
        Err(error) => return Err(error),
    };
    let bucket = format!("atlas-mcp:{}", access.id);
    laravel::rate_limit::attempt(&bucket, laravel::rate_limit::Limit::per_minute(120)).await??;
    let context = Context::current().ok_or_else(|| laravel::abort(500))?;
    let mut request = request.into_http();
    request.headers_mut().remove(header::AUTHORIZATION);
    request.extensions_mut().insert(ToolSession { access, context });
    let service = match &remote {
        Some(resource) => REMOTE_SERVICE.get_or_init(|| {
            service(
                service_config()
                    .with_allowed_hosts([&resource.authority])
                    .with_allowed_origins([&resource.origin]),
            )
        }),
        None => LOCAL_SERVICE.get_or_init(|| service(service_config())),
    };
    let response = service
        .clone()
        .oneshot(request)
        .await
        .expect("MCP HTTP service is infallible");
    Ok(Response::from_http(response.map(Body::new)).with_header("Cache-Control", "no-store"))
}

pub async fn metadata() -> laravel::Result<Response> {
    let resource = oauth::Resource::configured().ok_or_else(|| laravel::abort(404))?;
    Ok(Json(json!({
        "resource": resource.url,
        "authorization_servers": [resource.issuer],
        "scopes_supported": oauth::SCOPES,
        "bearer_methods_supported": ["header"],
    }))
    .into_response()
    .with_header("Cache-Control", "no-store"))
}

fn challenge(resource: Option<&oauth::Resource>, status: StatusCode) -> Response {
    let mut header = "Bearer".to_owned();
    if let Some(resource) = resource {
        header = format!(
            "Bearer resource_metadata=\"{}{}\"",
            resource.origin,
            oauth::METADATA_PATH
        );
        if status == StatusCode::FORBIDDEN {
            header.push_str(&format!(", error=\"insufficient_scope\", scope=\"{}\"", oauth::READ));
        }
    }
    status
        .into_response()
        .with_header("WWW-Authenticate", header)
        .with_header("Cache-Control", "no-store")
}

fn service_config() -> StreamableHttpServerConfig {
    StreamableHttpServerConfig::default()
        .with_legacy_session_mode(false)
        .with_json_response(true)
}

fn service(config: StreamableHttpServerConfig) -> Service {
    StreamableHttpService::new(|| Ok(AtlasTools::new()), Default::default(), config)
}
