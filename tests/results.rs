use app::{
    actions::{drafts, exams},
    imports,
    models::Teacher,
};
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn teacher_results_rank_ties_per_version_and_participants_can_only_review_own_work(
    app: Application,
) -> laravel::Result<()> {
    app::actions::identity::bootstrap("teacher", "results-fixture-password".into()).await?;
    let teacher = Teacher::account().await?.unwrap();
    let version = drafts::create("Đề xếp hạng", drafts::Source::Txt).await?;
    let inputs = imports::parse(
        "Câu 1: Một?\n*A. Một\nB. Hai\nC. Ba\nD. Bốn\nGiải thích: Một\n\nCâu 2: Hai?\nA. Một\n*B. Hai\nC. Ba\nD. Bốn\nGiải thích: Hai"
    ).questions.into_iter().map(|item| item.question).collect();
    drafts::add_batch(version, "rank-fixture", inputs).await?;
    drafts::submit(version).await?;
    let code = exams::publish(version, 1).await?;
    let path = format!("/api/v1/public/exams/{code}/join");
    let mut ids = Vec::new();
    let mut viewer = None;

    for (tag, name, finalize) in [("1a", "Lan", true), ("2a", "Mai", true), ("3a", "Hoa", false)] {
        let joined = app
            .post(&path)
            .header("Idempotency-Key", tag.repeat(32))
            .json(json!({"participant_name":name}))
            .await;
        joined.assert_ok();
        let id = joined.json()["id"].as_i64().unwrap();
        ids.push(id);
        let base = format!("/api/v1/attempts/{id}");
        let page = app.get(format!("{base}/questions")).with_cookies_from(&joined).await;
        page.assert_ok();
        let question = page.json()["entries"][0]["id"].as_i64().unwrap();
        let option = page.json()["entries"][0]["options"][0]["id"].as_i64().unwrap();
        app.put(format!("{base}/answers/{question}"))
            .with_cookies_from(&joined)
            .json(json!({"selected_option_id":option,"revision":1}))
            .await
            .assert_ok();
        if finalize {
            app.post(format!("{base}/submit"))
                .with_cookies_from(&joined)
                .await
                .assert_ok();
            let review = app
                .get(format!("{base}/review?filter=unanswered"))
                .with_cookies_from(&joined)
                .await;
            review.assert_ok();
            assert_eq!(review.json()["entries"].as_array().unwrap().len(), 1);
            assert_eq!(review.json()["entries"][0]["position"], 2);
            app.get(format!("{base}/review?filter=incorrect"))
                .with_cookies_from(&joined)
                .await
                .assert_ok()
                .assert_json(json!({"entries":[],"next":null}));
        } else {
            app.get(format!("{base}/review"))
                .with_cookies_from(&joined)
                .await
                .assert_status(409);
            app.get(format!("/api/v1/attempts/{}/review", ids[0]))
                .with_cookies_from(&joined)
                .await
                .assert_not_found();
            app.get(format!("/result/{id}/leaderboard"))
                .with_cookies_from(&joined)
                .await
                .assert_status(409);
            app.get(format!("/result/{}/leaderboard", ids[0]))
                .with_cookies_from(&joined)
                .await
                .assert_not_found();
        }
        if tag == "1a" {
            viewer = Some(joined);
        }
    }

    db::query!("ALTER TABLE exam_attempts DISABLE TRIGGER attempt_guard")
        .unprepared()
        .await?;
    db::query!(
        "UPDATE exam_attempts SET finished_at = started_at + INTERVAL '12 seconds'
         WHERE exam_version_id = {version} AND status = 'submitted'"
    )
    .update()
    .await?;
    db::query!("ALTER TABLE exam_attempts ENABLE TRIGGER attempt_guard")
        .unprepared()
        .await?;

    let leaderboard = format!("/api/v1/admin/exam-versions/{version}/leaderboard");
    app.get(&leaderboard)
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    let ranking = app.get(&leaderboard).acting_as(&teacher).await;
    ranking.assert_ok();
    assert_eq!(ranking.json()["entries"].as_array().unwrap().len(), 2);
    assert_eq!(ranking.json()["entries"][0]["rank"], 1);
    assert_eq!(ranking.json()["entries"][1]["rank"], 1);
    let monitor = format!("/api/v1/admin/exam-versions/{version}/attempts");
    let active = ids[2];
    db::query!("ALTER TABLE exam_attempts DISABLE TRIGGER attempt_guard")
        .unprepared()
        .await?;
    db::query!(
        "UPDATE exam_attempts SET started_at = clock_timestamp() - INTERVAL '80 seconds',
         last_seen_at = clock_timestamp() - INTERVAL '79 seconds' WHERE exam_attempts.id = {active}"
    )
    .update()
    .await?;
    db::query!("ALTER TABLE exam_attempts ENABLE TRIGGER attempt_guard")
        .unprepared()
        .await?;
    let monitoring = app.get(&monitor).acting_as(&teacher).await;
    monitoring.assert_ok();
    assert_eq!(monitoring.json()["entries"].as_array().unwrap().len(), 3);
    assert_eq!(monitoring.json()["entries"][0]["status"], "in_progress");
    assert_eq!(monitoring.json()["entries"][0]["answered"], 1);
    assert_eq!(monitoring.json()["entries"][0]["possibly_disconnected"], true);
    let first_id = ids[0];
    app.get(format!("/admin/attempts/{first_id}/review"))
        .acting_as(&teacher)
        .await
        .assert_inertia()
        .component("Exam/Result")
        .equals("teacher", true);

    for nonce in 0x40..0x54 {
        let joined = app
            .post(&path)
            .header("Idempotency-Key", format!("{nonce:02x}").repeat(32))
            .json(json!({"participant_name":format!("Lượt thi {nonce}")}))
            .await;
        joined.assert_ok();
        let id = joined.json()["id"].as_i64().unwrap();
        app.post(format!("/api/v1/attempts/{id}/submit"))
            .with_cookies_from(&joined)
            .await
            .assert_ok();
    }
    let viewer = viewer.unwrap();
    let my_ranking = format!("/result/{first_id}/leaderboard");
    app.get(&my_ranking).await.assert_not_found();
    app.get(format!("/result/{first_id}"))
        .with_cookies_from(&viewer)
        .await
        .assert_inertia()
        .component("Exam/Result")
        .has_count("leaders", 3)
        .equals(
            "leaders.0",
            json!({"rank":1,"elapsed_seconds":12,"score":"5.00","is_viewer":true}),
        )
        .equals(
            "leaders.1",
            json!({"rank":1,"elapsed_seconds":12,"score":"5.00","is_viewer":false}),
        )
        .equals("leaders.2.rank", 3);
    let full = app.get(&my_ranking).with_cookies_from(&viewer).await;
    full.assert_ok().assert_header_contains("cache-control", "no-store");
    let page = full.assert_inertia();
    page.component("Exam/Leaderboard")
        .has_count("ranking.entries", 20)
        .each("ranking.entries", |entry| {
            entry.missing("participant_name").missing("attempt_id").etc()
        });
    let next = page.prop("ranking.next").and_then(|next| next.as_i64()).unwrap();

    let v2 = exams::fork(version).await?;
    drafts::submit(v2).await?;
    assert_eq!(exams::publish(v2, 1).await?, code);
    app.get(format!("/api/v1/admin/exam-versions/{v2}/leaderboard"))
        .acting_as(&teacher)
        .await
        .assert_ok()
        .assert_json(json!({"entries":[],"next":null}));
    let newer = app
        .post(&path)
        .header("Idempotency-Key", "7a".repeat(32))
        .json(json!({"participant_name":"Thí sinh phiên bản mới"}))
        .await;
    newer.assert_ok();
    let newer_id = newer.json()["id"].as_i64().unwrap();
    app.post(format!("/api/v1/attempts/{newer_id}/submit"))
        .with_cookies_from(&newer)
        .await
        .assert_ok();
    app.get(format!("/result/{newer_id}/leaderboard"))
        .with_cookies_from(&newer)
        .await
        .assert_inertia()
        .has_count("ranking.entries", 1)
        .equals("ranking.entries.0.is_viewer", true);
    app.get(format!("{my_ranking}?after={next}"))
        .with_cookies_from(&viewer)
        .await
        .assert_inertia()
        .has_count("ranking.entries", 2)
        .equals("ranking.next", json!(null));
    Ok(())
}
