use app::models::Teacher;
use laravel::db;
use laravel::testing::prelude::*;
use serde_json::Value;

async fn teacher() -> laravel::Result<Teacher> {
    db::query!("INSERT INTO admin_accounts (id, username, password_hash) VALUES (1, 'teacher', '$argon2id$fixture')")
        .insert()
        .await?;
    Ok(Teacher::account().await?.unwrap())
}

fn question(content: &str) -> Value {
    json!({
        "type": "single_choice",
        "content": content,
        "options": [
            {"key":"A", "content":"Một"}, {"key":"B", "content":"Hai"},
            {"key":"C", "content":"Ba"}, {"key":"D", "content":"Bốn"}
        ],
        "correct_option": "B",
        "explanation": null
    })
}

#[laravel::test]
async fn bank_keeps_old_versions_and_archives_without_deleting(app: Application) -> laravel::Result<()> {
    app.get("/api/v1/admin/questions")
        .header("Accept", "application/json")
        .await
        .assert_unauthorized();
    let teacher = teacher().await?;
    let created = app
        .post("/api/v1/admin/questions")
        .acting_as(&teacher)
        .json(json!({ "question": question("Nội dung cũ") }))
        .await;
    created.assert_ok();
    let id = created.json()["id"].as_i64().unwrap();
    let old = created.json()["version_id"].as_i64().unwrap();
    let updated = app
        .patch(format!("/api/v1/admin/questions/{id}"))
        .acting_as(&teacher)
        .json(json!({ "question": question("Nội dung mới"), "expected_version_id": old }))
        .await;
    updated.assert_ok();
    let new = updated.json()["version_id"].as_i64().unwrap();
    assert_ne!(new, old);
    let stale = app
        .patch(format!("/api/v1/admin/questions/{id}"))
        .acting_as(&teacher)
        .json(json!({ "question": question("Ghi đè"), "expected_version_id": old }))
        .await;
    stale.assert_status(409);
    let bank = app
        .get("/api/v1/admin/questions?search=m%E1%BB%9Bi")
        .header("Accept", "application/json")
        .acting_as(&teacher)
        .await;
    bank.assert_ok();
    assert_eq!(bank.json()["entries"][0]["version_id"], new);
    app.delete(format!("/api/v1/admin/questions/{id}"))
        .acting_as(&teacher)
        .await
        .assert_ok();
    let archived = app
        .get("/api/v1/admin/questions")
        .header("Accept", "application/json")
        .acting_as(&teacher)
        .await;
    archived.assert_ok().assert_json(json!({"entries":[],"next":null}));
    assert_eq!(
        db::query!("SELECT content FROM question_versions WHERE id = {old}")
            .scalar::<String>()
            .await?
            .as_deref(),
        Some("Nội dung cũ"),
    );
    Ok(())
}

#[laravel::test]
async fn import_replays_batches_without_duplication_and_queues_draft(app: Application) -> laravel::Result<()> {
    let teacher = teacher().await?;
    let parse_path = "/api/v1/admin/import/parse";
    app.post(parse_path)
        .json(json!({"text":"not a question"}))
        .await
        .assert_unauthorized();
    let preview = app
        .post(parse_path)
        .acting_as(&teacher)
        .json(json!({"text":include_str!("fixtures/import-valid.txt")}))
        .await;
    preview.assert_ok();
    assert_eq!(preview.json()["questions"][0]["line"], 2);
    assert_eq!(preview.json()["questions"][0]["question"]["correct_option"], "B");
    let draft = app
        .post("/api/v1/admin/drafts")
        .acting_as(&teacher)
        .json(json!({"title":"Đề kiểm thử nhập TXT","source":"txt"}))
        .await;
    draft.assert_ok();
    let id = draft.json()["id"].as_i64().unwrap();
    let path = format!("/api/v1/admin/drafts/{id}/batches");

    let mut valid = question("Câu hợp lệ");
    let mut invalid = question("Câu lỗi trong lô");
    invalid["options"].as_array_mut().unwrap().pop();
    app.post(&path)
        .acting_as(&teacher)
        .json(json!({"idempotency_key":"invalid","questions":[valid,invalid]}))
        .await
        .assert_unprocessable();
    assert_eq!(
        db::query!("SELECT count(*) FROM questions").scalar::<i64>().await?,
        Some(0)
    );
    assert_eq!(
        db::query!("SELECT count(*) FROM import_batches")
            .scalar::<i64>()
            .await?,
        Some(0)
    );

    for (batch, count) in [(0, 50), (1, 50), (2, 1)] {
        let payload = json!({
            "idempotency_key": format!("batch-{batch}"),
            "questions": (0..count).map(|index| question(&format!("Câu {batch}-{index}"))).collect::<Vec<_>>()
        });
        for _ in 0..2 {
            app.post(&path)
                .acting_as(&teacher)
                .json(&payload)
                .await
                .assert_ok()
                .assert_json(json!({"accepted_count": count}));
        }
    }
    valid["content"] = json!("Nội dung khác");
    app.post(&path)
        .acting_as(&teacher)
        .json(json!({"idempotency_key":"batch-0","questions":[valid]}))
        .await
        .assert_status(409);
    app.post(format!("/api/v1/admin/drafts/{id}/submit"))
        .acting_as(&teacher)
        .await
        .assert_ok();
    assert_eq!(
        db::query!("SELECT count(*) FROM exam_questions WHERE exam_version_id = {id}")
            .scalar::<i64>()
            .await?,
        Some(101)
    );
    assert_eq!(
        db::query!("SELECT count(*) FROM import_batches WHERE exam_version_id = {id}")
            .scalar::<i64>()
            .await?,
        Some(3)
    );
    app.get("/admin/review")
        .acting_as(&teacher)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Admin/Review")
        .equals("entries.0.question_count", 101);
    app.get("/").await.assert_dont_see("Đề kiểm thử nhập TXT");
    Ok(())
}

#[laravel::test]
async fn failed_write_rolls_back_the_entire_import_batch(app: Application) -> laravel::Result<()> {
    let teacher = teacher().await?;
    let created = app
        .post("/api/v1/admin/questions")
        .acting_as(&teacher)
        .json(json!({ "question": question("Câu có sẵn") }))
        .await;
    created.assert_ok();
    let version = created.json()["version_id"].as_i64().unwrap();
    let id = app::actions::drafts::create("Đề sát giới hạn vị trí", app::actions::drafts::Source::Txt).await?;
    app::actions::drafts::add_from_bank(id, version).await?;
    db::query!("UPDATE exam_questions SET position = 2147483646 WHERE exam_version_id = {id}")
        .update()
        .await?;

    app.post(format!("/api/v1/admin/drafts/{id}/batches"))
        .acting_as(&teacher)
        .json(json!({"idempotency_key":"rollback","questions":[question("Câu một"), question("Câu hai")]}))
        .await
        .assert_status(500);

    for table_count in [
        db::query!("SELECT count(*) FROM questions").scalar::<i64>().await?,
        db::query!("SELECT count(*) FROM question_versions")
            .scalar::<i64>()
            .await?,
        db::query!("SELECT count(*) FROM exam_questions WHERE exam_version_id = {id}")
            .scalar::<i64>()
            .await?,
    ] {
        assert_eq!(table_count, Some(1));
    }
    assert_eq!(
        db::query!("SELECT count(*) FROM import_batches WHERE exam_version_id = {id}")
            .scalar::<i64>()
            .await?,
        Some(0)
    );
    Ok(())
}
