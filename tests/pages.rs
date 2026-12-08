use laravel::testing::prelude::*;

#[laravel::test]
async fn public_home_renders_inertia(app: Application) {
    app.get("/").await.assert_ok().assert_inertia().component("Home");
}

#[laravel::test]
async fn app_is_live_and_database_schema_is_ready(app: Application) {
    app.get("/healthz").await.assert_ok();
    app.get("/readyz")
        .await
        .assert_ok()
        .assert_json(json!({ "ready": true }))
        .assert_header("Cache-Control", "no-store");
}
