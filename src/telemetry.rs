use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use laravel::{
    db,
    http::{Next, middleware},
    prelude::*,
};

struct Counters {
    requests: AtomicU64,
    errors: AtomicU64,
    elapsed_ms: AtomicU64,
    buckets: [AtomicU64; BOUNDS_MS.len() + 1],
}

const LABELS: [&str; 7] = ["http", "save", "confirm", "import", "join", "questions", "submit"];
const BOUNDS_MS: [u64; 10] = [10, 25, 50, 100, 200, 300, 500, 1_000, 2_500, 5_000];
static GROUPS: [Counters; LABELS.len()] = [const {
    Counters {
        requests: AtomicU64::new(0),
        errors: AtomicU64::new(0),
        elapsed_ms: AtomicU64::new(0),
        buckets: [const { AtomicU64::new(0) }; BOUNDS_MS.len() + 1],
    }
}; LABELS.len()];

#[middleware]
pub async fn observe(request: Request, next: Next) -> Response {
    let path = request.path();
    let group = if path.starts_with("/api/v1/attempts/") {
        match path.rsplit('/').next() {
            Some("confirm") => 2,
            Some("questions") => 5,
            Some("submit") => 6,
            _ if path.contains("/answers/") => 1,
            _ => 0,
        }
    } else if path.starts_with("/api/v1/public/exams/") && path.ends_with("/join") {
        4
    } else if path == "/api/v1/admin/import/parse" || path.ends_with("/batches") {
        3
    } else {
        0
    };
    let start = Instant::now();
    let response = next.run(request).await;
    record(&GROUPS[0], response.status().as_u16(), start.elapsed());
    if group > 0 {
        record(&GROUPS[group], response.status().as_u16(), start.elapsed());
    }
    response
}

pub async fn metrics(request: Request) -> laravel::Result<Response> {
    let enabled = laravel::config().section::<crate::config::atlas::Atlas>().local_metrics;
    if !enabled || !request.ip().is_loopback() {
        return Err(laravel::abort(404));
    }
    let mut body = String::from("# TYPE atlas_request_duration_milliseconds histogram\n");
    use std::fmt::Write;
    for (group, values) in LABELS.iter().zip(&GROUPS) {
        let _ = writeln!(
            body,
            "atlas_requests_total{{group=\"{group}\"}} {}",
            values.requests.load(Relaxed)
        );
        let _ = writeln!(
            body,
            "atlas_request_errors_total{{group=\"{group}\"}} {}",
            values.errors.load(Relaxed)
        );
        let _ = writeln!(
            body,
            "atlas_request_duration_milliseconds_total{{group=\"{group}\"}} {}",
            values.elapsed_ms.load(Relaxed)
        );
        let mut cumulative = 0;
        for (bound, bucket) in BOUNDS_MS.iter().zip(&values.buckets) {
            cumulative += bucket.load(Relaxed);
            let _ = writeln!(
                body,
                "atlas_request_duration_milliseconds_bucket{{group=\"{group}\",le=\"{bound}\"}} {cumulative}"
            );
        }
        cumulative += values.buckets[BOUNDS_MS.len()].load(Relaxed);
        let _ = writeln!(
            body,
            "atlas_request_duration_milliseconds_bucket{{group=\"{group}\",le=\"+Inf\"}} {cumulative}\n\
             atlas_request_duration_milliseconds_count{{group=\"{group}\"}} {cumulative}\n\
             atlas_request_duration_milliseconds_sum{{group=\"{group}\"}} {}",
            values.elapsed_ms.load(Relaxed)
        );
    }
    let query = db::query!(
        "SELECT count(*) FROM exam_attempts WHERE status = 'in_progress' AND (expires_at IS NULL OR expires_at > statement_timestamp())"
    );
    if let Ok(Ok(Some(active))) = tokio::time::timeout(Duration::from_secs(1), query.scalar::<i64>()).await {
        let _ = writeln!(body, "atlas_active_attempts {active}");
    }
    if let Ok(connection) = db::default_connection_for::<db::sqlx::Postgres>()
        && let Ok(Ok(pool)) = tokio::time::timeout(Duration::from_secs(1), connection.native_pool()).await
    {
        let _ = writeln!(body, "atlas_db_pool_connections {}", pool.size());
        let _ = writeln!(body, "atlas_db_pool_idle_connections {}", pool.num_idle());
    }
    Ok(Response::new(body)
        .with_header("Content-Type", "text/plain; version=0.0.4; charset=utf-8")
        .with_header("Cache-Control", "no-store"))
}

fn record(metrics: &Counters, status: u16, elapsed: Duration) {
    let milliseconds = elapsed.as_millis() as u64;
    let bucket = BOUNDS_MS.partition_point(|&bound| bound < milliseconds);
    metrics.requests.fetch_add(1, Relaxed);
    metrics.elapsed_ms.fetch_add(milliseconds, Relaxed);
    metrics.buckets[bucket].fetch_add(1, Relaxed);
    if status >= 400 {
        metrics.errors.fetch_add(1, Relaxed);
    }
}
