use laravel::db;
use laravel::testing::prelude::*;

const TEST_PASSWORD: &str = "atlas-test-passphrase";

#[laravel::test]
async fn bootstrap_and_session_lifecycle(app: Application) -> laravel::Result<()> {
    app.get("/admin").await.assert_redirect_to("/admin/login");
    app.get("/admin")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.get("/register").await.assert_not_found();

    app.command("atlas:teacher")
        .expects_question("Tên đăng nhập", "teacher")
        .expects_password("Mật khẩu", TEST_PASSWORD)
        .expects_password("Nhập lại mật khẩu", TEST_PASSWORD)
        .await
        .assert_successful()
        .assert_output_missing(TEST_PASSWORD)
        .assert_error_output_missing(TEST_PASSWORD);

    assert!(!app::actions::identity::bootstrap("second", "test-other-passphrase".to_owned()).await?);
    let hash = db::query!("SELECT password_hash FROM admin_accounts WHERE username = 'teacher'")
        .scalar::<String>()
        .await?
        .expect("Teacher account");
    assert!(hash.starts_with("$argon2id$"));

    let login_page = app.get("/admin/login").await;
    login_page.assert_ok().assert_inertia().component("Admin/Login");
    let guest_cookie = login_page.cookie("atlas_quizz_session").expect("Guest session cookie");

    app.post("/admin/login")
        .with_cookies_from(&login_page)
        .header("Sec-Fetch-Site", "cross-site")
        .form([("username", "teacher"), ("password", TEST_PASSWORD)])
        .await
        .assert_status(419);

    app.post("/admin/login")
        .with_cookies_from(&login_page)
        .json(json!({ "username": "teacher", "password": "wrong password" }))
        .await
        .assert_unprocessable();

    let signed_in = app
        .post("/admin/login")
        .with_cookies_from(&login_page)
        .form([("username", "teacher"), ("password", TEST_PASSWORD)])
        .await;
    signed_in.assert_redirect_to("/admin");
    assert_ne!(
        signed_in.cookie("atlas_quizz_session").as_deref(),
        Some(guest_cookie.as_str())
    );
    assert!(signed_in.headers().get_all("set-cookie").iter().any(|header| {
        let cookie = header.to_str().unwrap().to_ascii_lowercase();
        cookie.starts_with("atlas_quizz_session=")
            && cookie.contains("httponly")
            && cookie.contains("secure")
            && cookie.contains("samesite=lax")
    }));

    app.get("/admin")
        .with_cookies_from(&login_page)
        .await
        .assert_redirect_to("/admin/login");
    assert_eq!(
        db::query!("SELECT count(*) FROM sessions WHERE user_id = 1")
            .scalar::<i64>()
            .await?,
        Some(1),
    );
    let overview = app.get("/admin").with_cookies_from(&signed_in).await;
    overview.assert_ok().assert_header("Cache-Control", "private, no-store");
    overview
        .assert_inertia()
        .component("Admin/Overview")
        .equals("username", "teacher");
    overview.assert_dont_see(&hash);

    app.post("/admin/logout")
        .with_cookies_from(&signed_in)
        .header("Sec-Fetch-Site", "cross-site")
        .await
        .assert_status(419);
    app.post("/admin/logout")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/");
    app.get("/admin")
        .with_cookies_from(&signed_in)
        .await
        .assert_redirect_to("/admin/login");
    assert_eq!(
        db::query!("SELECT count(*) FROM sessions WHERE user_id = 1")
            .scalar::<i64>()
            .await?,
        Some(0),
    );
    Ok(())
}

#[laravel::test]
async fn repeated_logins_are_throttled(app: Application) {
    for _ in 0..5 {
        app.post("/admin/login")
            .json(json!({ "username": "teacher", "password": "wrong password" }))
            .await
            .assert_unprocessable();
    }
    app.post("/admin/login")
        .json(json!({ "username": "teacher", "password": "wrong password" }))
        .await
        .assert_status(429)
        .assert_header_present("Retry-After");
}

#[laravel::test]
async fn changing_teacher_password_revokes_previous_sessions(app: Application) -> laravel::Result<()> {
    const NEW_PASSWORD: &str = "atlas-rotated-passphrase";
    assert!(app::actions::identity::bootstrap("teacher", TEST_PASSWORD.to_owned()).await?);

    let previous_session = app
        .post("/admin/login")
        .form([("username", "teacher"), ("password", TEST_PASSWORD)])
        .await;
    previous_session.assert_redirect_to("/admin");

    app.command("atlas:teacher-password")
        .expects_password("Mật khẩu", NEW_PASSWORD)
        .expects_password("Nhập lại mật khẩu", NEW_PASSWORD)
        .await
        .assert_successful()
        .assert_output_missing(NEW_PASSWORD)
        .assert_error_output_missing(NEW_PASSWORD);

    app.get("/admin")
        .with_cookies_from(&previous_session)
        .await
        .assert_redirect_to("/admin/login");
    app.get("/api/v1/admin/questions")
        .with_cookies_from(&previous_session)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.post("/admin/login")
        .json(json!({ "username": "teacher", "password": TEST_PASSWORD }))
        .await
        .assert_unprocessable();

    let current_session = app
        .post("/admin/login")
        .form([("username", "teacher"), ("password", NEW_PASSWORD)])
        .await;
    current_session.assert_redirect_to("/admin");
    app.get("/admin").with_cookies_from(&current_session).await.assert_ok();
    Ok(())
}
