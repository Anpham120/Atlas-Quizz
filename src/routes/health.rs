use std::time::Duration;

use laravel::{db, prelude::*};
use serde_json::json;

pub fn routes(route: &mut Router) {
    route.get("/readyz", readiness);
    route.get("/metrics", crate::telemetry::metrics);
    route.get(
        "/.well-known/oauth-protected-resource/mcp",
        crate::integrations::mcp::metadata,
    );
    route.get(
        "/.well-known/oauth-protected-resource",
        crate::integrations::mcp::metadata,
    );
    use laravel::axum::http::Method;
    route.on(
        &[Method::GET, Method::POST, Method::DELETE],
        "/mcp",
        crate::integrations::mcp::handle,
    );
}

async fn readiness() -> Response {
    let check = db::query!(
        "SELECT 1 WHERE to_regclass('admin_accounts') IS NOT NULL
         AND to_regclass('sessions') IS NOT NULL
         AND to_regclass('v_attempt_results') IS NOT NULL AND to_regclass('join_receipts') IS NOT NULL
         AND to_regclass('mcp_credentials') IS NOT NULL"
    );
    let (status, ready) = match tokio::time::timeout(Duration::from_secs(2), check.select_one()).await {
        Ok(Ok(Some(_))) => (200, true),
        _ => (503, false),
    };
    Json(json!({ "ready": ready }))
        .into_response()
        .with_status(status)
        .with_header("Cache-Control", "no-store")
}
