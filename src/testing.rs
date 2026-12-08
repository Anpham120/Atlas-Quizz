use laravel::Application;
use laravel::db::sqlx::postgres::PgConnectOptions;

pub fn create() -> Application {
    let url = std::env::var("ATLAS_TEST_DATABASE_URL")
        .expect("Set ATLAS_TEST_DATABASE_URL to a disposable PostgreSQL atlas_quizz_test database");
    let options: PgConnectOptions = url.parse().expect("Invalid PostgreSQL test URL");
    assert_eq!(
        options.get_database(),
        Some("atlas_quizz_test"),
        "Use a dedicated test database"
    );
    crate::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_env("DATABASE_URL", url)
        .with_envs([
            ("APP_NAME", "Atlas Quizz"),
            ("APP_ENV", "testing"),
            ("APP_DEBUG", "false"),
            ("APP_KEY", "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA="),
            ("APP_URL", "https://atlas.test"),
            ("DB_CONNECTION", "postgres"),
            ("SESSION_COOKIE", "atlas_quizz_session"),
            ("INERTIA_SSR", "false"),
            ("OTEL_SDK_DISABLED", "true"),
            ("QUEUE_CONNECTION", "sync"),
        ])
        .refresh_database()
        .create()
}
