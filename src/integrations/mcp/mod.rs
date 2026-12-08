mod tools;

use std::sync::OnceLock;

use laravel::axum::{body::Body, http::header};
use laravel::context::Context;
use laravel::prelude::*;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::never::NeverSessionManager,
};
use tower::ServiceExt;

use crate::actions::connections::{self, Access};
use tools::AtlasTools;

type Service = StreamableHttpService<AtlasTools, NeverSessionManager>;
static SERVICE: OnceLock<Service> = OnceLock::new();

#[derive(Clone)]
struct ToolSession {
    access: Access,
    context: Context,
}

pub async fn handle(request: Request) -> laravel::Result<Response> {
    if !connections::local_enabled() || !request.ip().is_loopback() {
        return Err(laravel::abort(404));
    }
    let token = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    let Some(token) = token else {
        return Ok(unauthorized());
    };
    let access = match connections::authenticate(token).await {
        Ok(access) => access,
        Err(error) if error.status() == StatusCode::UNAUTHORIZED => return Ok(unauthorized()),
        Err(error) => return Err(error),
    };
    let bucket = format!("atlas-mcp:{}", access.id);
    laravel::rate_limit::attempt(&bucket, laravel::rate_limit::Limit::per_minute(120)).await??;
    let context = Context::current().ok_or_else(|| laravel::abort(500))?;
    let mut request = request.into_http();
    request.headers_mut().remove(header::AUTHORIZATION);
    request.extensions_mut().insert(ToolSession { access, context });
    let service = SERVICE.get_or_init(|| {
        StreamableHttpService::new(
            || Ok(AtlasTools::new()),
            Default::default(),
            StreamableHttpServerConfig::default()
                .with_legacy_session_mode(false)
                .with_json_response(true),
        )
    });
    let response = service
        .clone()
        .oneshot(request)
        .await
        .expect("MCP HTTP service is infallible");
    Ok(Response::from_http(response.map(Body::new)).with_header("Cache-Control", "no-store"))
}

fn unauthorized() -> Response {
    StatusCode::UNAUTHORIZED
        .into_response()
        .with_header("WWW-Authenticate", "Bearer")
        .with_header("Cache-Control", "no-store")
}
