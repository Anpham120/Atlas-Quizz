mod handle_inertia_requests;

use laravel::{
    cache,
    http::{Next, middleware},
    prelude::*,
};

pub use handle_inertia_requests::HandleInertiaRequests;

#[middleware]
pub async fn limit_exam_joins(request: Request, next: Next) -> laravel::Result<Response> {
    let key = format!("atlas-public-join:{}", request.ip());
    let count = cache::store("memory")?.increment_or_add(&key, 1, 1.minute()).await?;
    if count > 300 {
        return Ok(Json(serde_json::json!({ "message": "Vui lòng thử lại sau một phút." }))
            .into_response()
            .with_status(StatusCode::TOO_MANY_REQUESTS)
            .with_header("Retry-After", "60"));
    }
    Ok(next.run(request).await)
}
