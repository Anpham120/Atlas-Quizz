mod handle_inertia_requests;

use laravel::{
    cache, db,
    http::{Next, middleware},
    prelude::*,
};

pub use handle_inertia_requests::HandleInertiaRequests;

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
