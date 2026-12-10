use app::{
    actions::{drafts, exams},
    imports,
};
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn feedback_and_score_follow_revision_confirmation_and_session(app: Application) -> laravel::Result<()> {
    let code = publish("instant", 0).await?;
    let details = format!("/q/{code}");
    app.get(&details)
        .header("Sec-Fetch-Site", "none")
        .await
        .assert_ok()
        .assert_cookie_missing("atlas_quizz_session")
        .assert_cookie_missing("XSRF-TOKEN");
    let page = app.get(details).header("Sec-Fetch-Site", "").await;
    page.assert_ok().assert_cookie_present("atlas_quizz_session");
    let csrf = page.cookie("XSRF-TOKEN").expect("Guest CSRF token");
    let join = app
        .post(format!("/api/v1/public/exams/{code}/join"))
        .header("Origin", "https://atlas.test")
        .header("Idempotency-Key", "12".repeat(32))
        .json(json!({"participant_name":"Thí sinh"}))
        .await;
    join.assert_ok()
        .assert_cookie_missing("atlas_quizz_session")
        .assert_cookie_missing("XSRF-TOKEN");
    let id = join.json()["id"].as_i64().unwrap();
    let base = format!("/api/v1/attempts/{id}");
    app.get(format!("{base}/questions")).await.assert_not_found();
    let chunk = app.get(format!("{base}/questions")).with_cookies_from(&join).await;
    chunk
        .assert_ok()
        .assert_cookie_missing("atlas_quizz_session")
        .assert_dont_see("Lời giải kín")
        .assert_dont_see("is_correct");
    let questions = chunk.json();
    let question = questions["entries"][0]["id"].as_i64().unwrap();
    let wrong = questions["entries"][0]["options"][0]["id"].as_i64().unwrap();
    let correct = questions["entries"][0]["options"][1]["id"].as_i64().unwrap();
    let past_end = app
        .get(format!("{base}/questions?after=1"))
        .with_cookies_from(&join)
        .await;
    past_end
        .assert_ok()
        .assert_json(json!({"entries":[],"next":null,"total":1}));
    let target = format!("{base}/answers/{question}");
    let guess = json!({"selected_option_id":wrong,"revision":1});
    app.put(&target)
        .with_cookies_from(&join)
        .header("Sec-Fetch-Site", "cross-site")
        .header("Origin", "https://external.test")
        .json(&guess)
        .await
        .assert_status(419);
    app.put(&target)
        .with_cookies_from(&join)
        .header("Origin", "https://external.test")
        .json(&guess)
        .await
        .assert_status(419);
    app.put(&target)
        .header("Origin", "https://atlas.test")
        .json(&guess)
        .await
        .assert_not_found();
    app.put(&target)
        .with_cookies_from(&join)
        .json(json!({"selected_option_id":0,"revision":1}))
        .await
        .assert_unprocessable();
    let untouched = db::query!(
        "SELECT a.last_seen_at = a.started_at AND NOT EXISTS (SELECT 1 FROM attempt_answers WHERE attempt_id = a.id)
         FROM exam_attempts a WHERE a.id = {id}"
    )
    .scalar::<bool>()
    .await?;
    assert_eq!(untouched, Some(true));
    app.put(&target)
        .with_cookies_from(&join)
        .with_cookies_from(&page)
        .header("Sec-Fetch-Site", "none")
        .header("X-CSRF-TOKEN", &csrf)
        .json(json!({"selected_option_id":wrong,"revision":2}))
        .await
        .assert_ok()
        .assert_cookie_present("atlas_quizz_session");
    app.put(&target)
        .with_cookies_from(&join)
        .json(json!({"selected_option_id":correct,"revision":1}))
        .await
        .assert_status(409);
    let payload = json!({"selected_option_id":correct,"revision":3});
    for _ in 0..2 {
        let confirm = app
            .post(format!("{target}/confirm"))
            .with_cookies_from(&join)
            .header("Origin", "https://atlas.test")
            .json(&payload)
            .await;
        confirm.assert_ok().assert_cookie_missing("atlas_quizz_session");
        assert_eq!(confirm.json()["feedback"]["correct_option_id"], correct);
        assert_eq!(confirm.json()["feedback"]["is_correct"], true);
    }
    app.put(&target)
        .with_cookies_from(&join)
        .json(json!({"selected_option_id":wrong,"revision":4}))
        .await
        .assert_status(409);
    let html = app.get(format!("/exam/{id}")).with_cookies_from(&join).await;
    html.assert_ok().assert_see("Lời giải kín");
    app.get(format!("{base}/result"))
        .with_cookies_from(&join)
        .await
        .assert_status(409);
    for _ in 0..2 {
        let result = app.post(format!("{base}/submit")).with_cookies_from(&join).await;
        result.assert_ok();
        assert_eq!(result.json()["score"], "10.00");
    }
    app.get(format!("/result/{id}"))
        .with_cookies_from(&join)
        .await
        .assert_inertia()
        .component("Exam/Result");
    app.get(format!("/result/{id}")).await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn after_submit_stays_private_and_database_expiry_blocks_late_answers(app: Application) -> laravel::Result<()> {
    let code = publish("after_submit", 1).await?;
    let join = app
        .post(format!("/api/v1/public/exams/{code}/join"))
        .header("Idempotency-Key", "34".repeat(32))
        .json(json!({"participant_name":"Thí sinh"}))
        .await;
    join.assert_ok();
    let id = join.json()["id"].as_i64().unwrap();
    let base = format!("/api/v1/attempts/{id}");
    let chunk = app.get(format!("{base}/questions")).with_cookies_from(&join).await;
    chunk.assert_ok().assert_dont_see("Lời giải kín");
    let questions = chunk.json();
    let question = questions["entries"][0]["id"].as_i64().unwrap();
    let correct = questions["entries"][0]["options"][1]["id"].as_i64().unwrap();
    let target = format!("{base}/answers/{question}");
    let payload = json!({"selected_option_id":correct,"revision":1});
    app.post(format!("{target}/confirm"))
        .with_cookies_from(&join)
        .json(&payload)
        .await
        .assert_status(409);
    app.put(&target)
        .with_cookies_from(&join)
        .json(&payload)
        .await
        .assert_ok()
        .assert_dont_see("is_correct");
    app.get(format!("/exam/{id}"))
        .with_cookies_from(&join)
        .await
        .assert_dont_see("Lời giải kín");

    move_deadline_to_past(id).await?;
    app::actions::answers::expire_due().await?;
    app.put(&target)
        .with_cookies_from(&join)
        .json(json!({"selected_option_id":null,"revision":2}))
        .await
        .assert_status(409);
    let result = app.get(format!("{base}/result")).with_cookies_from(&join).await;
    result.assert_ok();
    assert_eq!(result.json()["status"], "expired");
    assert_eq!(result.json()["score"], "10.00");
    assert_eq!(
        db::query!("SELECT finished_at = expires_at FROM exam_attempts WHERE exam_attempts.id = {id}")
            .scalar::<bool>()
            .await?,
        Some(true)
    );
    Ok(())
}

#[laravel::test]
async fn save_replay_at_deadline_closes_attempt_before_acknowledging_saved_answer(
    app: Application,
) -> laravel::Result<()> {
    let code = publish("instant", 1).await?;
    let join = app
        .post(format!("/api/v1/public/exams/{code}/join"))
        .header("Idempotency-Key", "56".repeat(32))
        .json(json!({"participant_name":"Thí sinh gửi lại"}))
        .await;
    join.assert_ok();
    let id = join.json()["id"].as_i64().unwrap();
    let chunk = app
        .get(format!("/api/v1/attempts/{id}/questions"))
        .with_cookies_from(&join)
        .await;
    chunk.assert_ok();
    let questions = chunk.json();
    let question = questions["entries"][0]["id"].as_i64().unwrap();
    let option = questions["entries"][0]["options"][1]["id"].as_i64().unwrap();
    let target = format!("/api/v1/attempts/{id}/answers/{question}");
    let payload = json!({"selected_option_id":option,"revision":1});
    let saved = app.put(&target).with_cookies_from(&join).json(&payload).await;
    saved.assert_ok();
    app.put(&target)
        .with_cookies_from(&join)
        .json(&payload)
        .await
        .assert_ok()
        .assert_json(saved.json());

    move_deadline_to_past(id).await?;
    app.put(&target)
        .with_cookies_from(&join)
        .json(&payload)
        .await
        .assert_status(409);
    let result = app
        .get(format!("/api/v1/attempts/{id}/result"))
        .with_cookies_from(&join)
        .await;
    result.assert_ok();
    assert_eq!(result.json()["status"], "expired");
    assert_eq!(result.json()["score"], "10.00");
    app.put(&target)
        .with_cookies_from(&join)
        .json(&payload)
        .await
        .assert_ok()
        .assert_json(saved.json());
    app.put(&target).json(&payload).await.assert_not_found();
    Ok(())
}

async fn move_deadline_to_past(id: i64) -> laravel::Result<()> {
    db::query!("ALTER TABLE exam_attempts DISABLE TRIGGER attempt_guard")
        .unprepared()
        .await?;
    db::query!(
        "UPDATE exam_attempts SET started_at = clock_timestamp() - INTERVAL '2 minutes',
         expires_at = clock_timestamp() - INTERVAL '1 minute' WHERE exam_attempts.id = {id}"
    )
    .update()
    .await?;
    db::query!("ALTER TABLE exam_attempts ENABLE TRIGGER attempt_guard")
        .unprepared()
        .await?;
    Ok(())
}

async fn publish(mode: &str, minutes: i32) -> laravel::Result<String> {
    db::query!("INSERT INTO admin_accounts (id, username, password_hash) VALUES (1, 'teacher', '$argon2id$fixture')")
        .insert()
        .await?;
    let id = drafts::create("Đề kiểm thử trình thi", drafts::Source::Txt).await?;
    let questions = imports::parse("Câu 1: Hai?\nA. Một\n*B. Hai\nC. Ba\nD. Bốn\nGiải thích: Lời giải kín")
        .questions
        .into_iter()
        .map(|item| item.question)
        .collect();
    drafts::add_batch(id, "engine", questions).await?;
    exams::save(
        id,
        exams::Settings {
            title: "Đề kiểm thử trình thi".into(),
            description: None,
            duration_minutes: minutes,
            feedback_mode: mode.into(),
            advance_seconds: 3,
            password: exams::PasswordChange::Clear,
        },
    )
    .await?;
    drafts::submit(id).await?;
    exams::publish(id, 1).await
}
