use app::{
    actions::{drafts, identity},
    imports,
    models::Teacher,
};
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_public_join_quota_rejects_requests_above_capacity(app: Application) {
    let path = "/api/v1/public/exams/TESTJOIN/join";
    for _ in 0..300 {
        app.post(path).json(json!({})).await.assert_unprocessable();
    }
    app.post(path)
        .json(json!({}))
        .await
        .assert_status(429)
        .assert_header("Retry-After", "60");
}

#[laravel::test]
async fn only_published_versions_are_public_and_join_cookies_are_bound(app: Application) -> laravel::Result<()> {
    identity::bootstrap("teacher", "fixture-publication-password".into()).await?;
    let teacher = Teacher::account().await?.unwrap();
    let draft = drafts::create("Đề thử xuất bản", drafts::Source::Txt).await?;
    let questions = imports::parse("Câu 1: Bốn?\nA. Một\n*B. Bốn\nC. Ba\nD. Hai")
        .questions
        .into_iter()
        .map(|question| question.question)
        .collect();
    drafts::add_batch(draft, "publish-test", questions).await?;
    drafts::submit(draft).await?;
    let publish = format!("/api/v1/admin/drafts/{draft}/publish");
    app.post(&publish)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    app.post(&publish).acting_as(&teacher).await.assert_unprocessable();
    app.get("/").await.assert_dont_see("Đề thử xuất bản");

    let settings = json!({
        "title": "Đề mở có mật khẩu", "duration_minutes": 2, "feedback_mode": "after_submit",
        "advance_seconds": 5, "password_action": "set", "password": "fixture-exam-password"
    });
    let mut too_slow = settings.clone();
    too_slow["advance_seconds"] = json!(31);
    app.patch(format!("/api/v1/admin/drafts/{draft}"))
        .acting_as(&teacher)
        .json(too_slow)
        .await
        .assert_unprocessable();
    app.patch(format!("/api/v1/admin/drafts/{draft}"))
        .acting_as(&teacher)
        .json(settings)
        .await
        .assert_ok();

    let approved = app.post(&publish).acting_as(&teacher).await;
    approved.assert_ok();
    let code = approved.json()["code"].as_str().unwrap().to_owned();
    assert!(code.len() == 8 && code.bytes().all(|byte| byte.is_ascii_alphanumeric()));
    let detail = format!("/q/{code}");
    app.get("/").await.assert_see("Đề mở có mật khẩu");
    let public = app.get(&detail).await;
    public
        .assert_ok()
        .assert_header_contains("cache-control", "no-store")
        .assert_inertia()
        .component("Exam/Details")
        .equals("resume", json!(null))
        .equals("exam.requires_password", true);
    public.assert_dont_see("$argon2id$");
    public.assert_dont_see("fixture-exam-password");
    let path = format!("/api/v1/public/exams/{code}/join");
    let nonce = "1b".repeat(32);
    let second_nonce = "2c".repeat(32);
    app.post(&path)
        .header("Idempotency-Key", &nonce)
        .json(json!({"participant_name":"   ","password":"fixture-exam-password"}))
        .await
        .assert_unprocessable();
    app.post(&path)
        .header("Idempotency-Key", &nonce)
        .json(json!({"participant_name":"Người thi","password":"wrong"}))
        .await
        .assert_unprocessable();

    let input = json!({"participant_name":"Người thi","password":"fixture-exam-password"});
    let joined = app.post(&path).header("Idempotency-Key", &nonce).json(&input).await;
    joined.assert_ok();
    let id = joined.json()["id"].as_i64().unwrap();
    assert_eq!(joined.json()["advance_seconds"], 5);
    assert_eq!(
        joined.json()["expires_at"].as_i64().unwrap() - joined.json()["started_at"].as_i64().unwrap(),
        120_000
    );
    assert!(joined.headers().get_all("set-cookie").iter().any(|value| {
        let value = value.to_str().unwrap().to_ascii_lowercase();
        value.starts_with(&format!("atlas_attempt_{id}=")) && value.contains("httponly") && value.contains("secure")
    }));
    let replay = app.post(&path).header("Idempotency-Key", &nonce).json(&input).await;
    replay.assert_ok();
    assert_eq!(replay.json()["id"], id);
    assert_eq!(replay.json()["started_at"], joined.json()["started_at"]);
    assert_eq!(replay.json()["expires_at"], joined.json()["expires_at"]);
    app.post(&path)
        .header("Idempotency-Key", &nonce)
        .json(json!({"participant_name":"Tên khác","password":"fixture-exam-password"}))
        .await
        .assert_status(409);
    let second = app
        .post(&path)
        .header("Idempotency-Key", &second_nonce)
        .json(&input)
        .await;
    second.assert_ok();
    let second_id = second.json()["id"].as_i64().unwrap();
    assert_ne!(second_id, id);
    app.get(&detail)
        .with_cookies_from(&joined)
        .await
        .assert_inertia()
        .equals("resume", json!({"id":id,"in_progress":true}));
    app.get(&detail)
        .with_cookies_from(&joined)
        .with_cookies_from(&second)
        .await
        .assert_inertia()
        .equals("resume", json!({"id":second_id,"in_progress":true}));
    let second_token = second.cookie(&format!("atlas_attempt_{second_id}")).unwrap();
    app.get(&detail)
        .cookie(&format!("atlas_attempt_{id}"), second_token)
        .await
        .assert_inertia()
        .equals("resume", json!(null));
    app.get(format!("/exam/{id}"))
        .with_cookies_from(&joined)
        .await
        .assert_ok();
    app.get(format!("/exam/{id}"))
        .with_cookies_from(&second)
        .await
        .assert_not_found();

    let version = app::actions::exams::version(draft).await?;
    app.patch(format!("/api/v1/admin/exams/{}/availability", version.exam_id))
        .acting_as(&teacher)
        .json(json!({"is_open": false}))
        .await
        .assert_ok();
    app.get("/").await.assert_dont_see("Đề mở có mật khẩu");
    app.get(&detail).await.assert_inertia().equals("exam.is_open", false);
    app.get(&detail)
        .with_cookies_from(&joined)
        .await
        .assert_inertia()
        .equals("resume", json!({"id":id,"in_progress":true}));
    app.post(&path)
        .header("Idempotency-Key", "3d".repeat(32))
        .json(&input)
        .await
        .assert_status(409);
    app.get(format!("/exam/{id}"))
        .with_cookies_from(&joined)
        .await
        .assert_ok();

    let fork = app
        .post(format!("/api/v1/admin/exam-versions/{draft}/fork"))
        .acting_as(&teacher)
        .await;
    fork.assert_ok();
    let next = fork.json()["id"].as_i64().unwrap();
    let copied = db::query!("SELECT advance_seconds FROM exam_versions WHERE id = {next}")
        .scalar::<i32>()
        .await?;
    assert_eq!(copied, Some(5));
    app.patch(format!("/api/v1/admin/drafts/{next}"))
        .acting_as(&teacher)
        .json(json!({
            "title": "Đề phiên bản mới", "duration_minutes": 0, "feedback_mode": "after_submit",
            "advance_seconds": 0, "password_action": "clear"
        }))
        .await
        .assert_ok();
    drafts::submit(next).await?;
    let republished = app
        .post(format!("/api/v1/admin/drafts/{next}/publish"))
        .acting_as(&teacher)
        .await;
    republished.assert_ok().assert_json(json!({"code": code}));
    app.get(&detail)
        .with_cookies_from(&joined)
        .await
        .assert_inertia()
        .equals("exam.title", "Đề phiên bản mới")
        .equals("exam.requires_password", false)
        .equals("resume", json!({"id":id,"in_progress":true}));
    let unlimited = app
        .post(&path)
        .header("Idempotency-Key", "5d".repeat(32))
        .json(json!({"participant_name":"Người thi không giới hạn"}))
        .await;
    unlimited.assert_ok();
    assert!(unlimited.json()["expires_at"].is_null());
    let unlimited_id = unlimited.json()["id"].as_i64().unwrap();
    app.post(format!("/api/v1/attempts/{unlimited_id}/submit"))
        .with_cookies_from(&unlimited)
        .await
        .assert_ok();
    app.get(&detail)
        .with_cookies_from(&unlimited)
        .await
        .assert_inertia()
        .equals("resume", json!({"id":unlimited_id,"in_progress":false}));
    app.get(&detail)
        .with_cookies_from(&joined)
        .with_cookies_from(&unlimited)
        .await
        .assert_inertia()
        .equals("resume", json!({"id":id,"in_progress":true}));
    assert_eq!(
        db::query!("SELECT exam_version_id FROM exam_attempts WHERE id = {id}")
            .scalar::<i64>()
            .await?,
        Some(draft)
    );

    let separate = drafts::create("Đề khác", drafts::Source::Txt).await?;
    let questions = imports::parse("Câu 1: Hai?\n*A. Hai\nB. Ba\nC. Bốn\nD. Năm\nGiải thích: Hai.")
        .questions
        .into_iter()
        .map(|item| item.question)
        .collect();
    drafts::add_batch(separate, "resume-scope", questions).await?;
    drafts::submit(separate).await?;
    let another_code = app::actions::exams::publish(separate, 1).await?;
    app.get(format!("/q/{another_code}"))
        .with_cookies_from(&joined)
        .await
        .assert_inertia()
        .equals("resume", json!(null));

    db::query!("ALTER TABLE exam_attempts DISABLE TRIGGER attempt_guard")
        .unprepared()
        .await?;
    db::query!(
        "UPDATE exam_attempts SET started_at = statement_timestamp() - INTERVAL '3 minutes',
         expires_at = statement_timestamp() - INTERVAL '1 minute' WHERE id = {second_id}"
    )
    .update()
    .await?;
    db::query!("ALTER TABLE exam_attempts ENABLE TRIGGER attempt_guard")
        .unprepared()
        .await?;
    app.get(&detail)
        .with_cookies_from(&second)
        .await
        .assert_inertia()
        .equals("resume", json!({"id":second_id,"in_progress":false}));
    app.get(format!("/result/{second_id}"))
        .with_cookies_from(&second)
        .await
        .assert_inertia()
        .equals("summary.status", "expired");
    Ok(())
}
