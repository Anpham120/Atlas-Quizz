mod handle_inertia_requests;

use laravel::{
    cache, db,
    http::middleware::PreventRequestForgery,
    http::{Method, Next, header, middleware},
    prelude::*,
    session::StartSession,
};

pub use handle_inertia_requests::HandleInertiaRequests;

#[derive(Clone)]
struct ParticipantWithoutWebSession;

#[middleware]
pub async fn participant_entry_session(mut request: Request, next: Next) -> laravel::Result<Response> {
    if request.is_secure()
        && matches!(*request.method(), Method::GET | Method::HEAD)
        && matches!(
            request.header("Sec-Fetch-Site"),
            Some("none" | "same-origin" | "same-site" | "cross-site")
        )
    {
        request.extensions_mut().insert(ParticipantWithoutWebSession);
        return Ok(next.run(request).await);
    }
    StartSession.handle(request, next).await
}

#[middleware]
pub async fn participant_session(mut request: Request, next: Next) -> laravel::Result<Response> {
    // Match the framework's Fetch Metadata check and require an exact HTTPS origin for writes.
    if request.header("Sec-Fetch-Site") == Some("same-origin") && request.is_secure() {
        let origin = request.header(header::ORIGIN);
        if origin.is_some_and(|origin| origin != request.origin()) {
            request.headers_mut().remove("Sec-Fetch-Site");
        } else if origin.is_some() || matches!(*request.method(), Method::GET | Method::HEAD) {
            request.extensions_mut().insert(ParticipantWithoutWebSession);
            return Ok(next.run(request).await);
        }
    }
    StartSession.handle(request, next).await
}

#[middleware]
pub async fn participant_csrf(request: Request, next: Next) -> laravel::Result<Response> {
    if request.extension::<ParticipantWithoutWebSession>().is_some() {
        return Ok(next.run(request).await);
    }
    PreventRequestForgery::new().handle(request, next).await
}

#[middleware]
pub async fn limit_exam_joins(request: Request, next: Next) -> laravel::Result<Response> {
    let limit = 300i64;
    let key = format!("atlas-public-join:{}", request.ip());
    let local = laravel::config()
        .section::<crate::config::atlas::Atlas>()
        .join_local_quota;
    let granted = if local {
        cache::store("memory")?.increment_or_add(&key, 1, 1.minute()).await? <= limit
    } else {
        db::query!(
            "INSERT INTO cache (key, value, expiration) VALUES ({key}, '1', statement_timestamp() + interval '1 minute')
             ON CONFLICT (key) DO UPDATE SET
               value = CASE WHEN cache.expiration <= statement_timestamp() THEN '1' ELSE (cache.value::bigint + 1)::text END,
               expiration = CASE WHEN cache.expiration <= statement_timestamp() THEN excluded.expiration ELSE cache.expiration END
             WHERE cache.expiration <= statement_timestamp() OR cache.value::bigint < {limit}
             RETURNING 1::bigint"
        )
        .scalar::<i64>()
        .await?
        .is_some()
    };
    if !granted {
        return Ok(Json(serde_json::json!({ "message": "Vui lòng thử lại sau một phút." }))
            .into_response()
            .with_status(StatusCode::TOO_MANY_REQUESTS)
            .with_header("Retry-After", "60"));
    }
    Ok(next.run(request).await)
}
