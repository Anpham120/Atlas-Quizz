use std::time::Duration;

use laravel::db::sqlx::{self, AssertSqlSafe, Connection, PgConnection, postgres::PgConnectOptions};

#[tokio::test]
async fn postgres_serializes_sealing_publication_and_finalization() -> Result<(), sqlx::Error> {
    let url = std::env::var("ATLAS_TEST_DATABASE_URL").expect("Set ATLAS_TEST_DATABASE_URL");
    let options: PgConnectOptions = url.parse()?;
    assert_eq!(options.get_database(), Some("atlas_quizz_test"));
    let mut owner = PgConnection::connect_with(&options).await?;
    let txid: i64 = sqlx::query_scalar("SELECT txid_current()")
        .fetch_one(&mut owner)
        .await?;
    let schema = format!("atlas_race_{txid}");
    sqlx::raw_sql(AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&mut owner)
        .await?;

    let options = options.options([("search_path", schema.as_str()), ("lock_timeout", "5s")]);
    let result = exercise_races(&options).await;

    sqlx::raw_sql(AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&mut owner)
        .await?;
    result
}

async fn exercise_races(options: &PgConnectOptions) -> Result<(), sqlx::Error> {
    let mut writer = PgConnection::connect_with(options).await?;
    let mut contender = PgConnection::connect_with(options).await?;
    sqlx::raw_sql(include_str!("../database/migrations/atlas_schema.sql"))
        .execute(&mut writer)
        .await?;
    sqlx::raw_sql(
        "INSERT INTO admin_accounts (username, password_hash) VALUES ('fixture', '$argon2id$fixture');
         INSERT INTO questions DEFAULT VALUES;
         INSERT INTO question_versions (question_id, version_no, content, explanation)
         VALUES (1, 1, 'Câu hỏi', 'Giải thích');
         INSERT INTO question_options (question_version_id, position, content, is_correct)
         SELECT 1, n, 'Lựa chọn', n = 1 FROM generate_series(1, 4) n;",
    )
    .execute(&mut writer)
    .await?;

    {
        let mut transaction = writer.begin().await?;
        sqlx::query("UPDATE question_versions SET sealed_at = clock_timestamp() WHERE id = 1")
            .execute(&mut *transaction)
            .await?;
        let deletion = sqlx::query("DELETE FROM question_options WHERE question_version_id = 1 AND position = 4")
            .execute(&mut contender);
        tokio::pin!(deletion);
        assert!(
            tokio::time::timeout(Duration::from_millis(150), &mut deletion)
                .await
                .is_err()
        );
        transaction.commit().await?;
        let error = deletion.await.expect_err("A sealed question may not lose an option");
        assert!(error.to_string().contains("Options of sealed version are immutable"));
    }

    sqlx::raw_sql(
        "INSERT INTO exams DEFAULT VALUES;
         INSERT INTO exam_versions (exam_id, version_no, title) VALUES (1, 1, 'Đề thi');
         INSERT INTO exam_questions (exam_version_id, question_version_id, position) VALUES (1, 1, 1);
         UPDATE exam_versions SET status = 'pending_review', submitted_at = clock_timestamp() WHERE id = 1;",
    )
    .execute(&mut writer)
    .await?;

    {
        let mut transaction = writer.begin().await?;
        sqlx::query("DELETE FROM exam_questions WHERE exam_version_id = 1")
            .execute(&mut *transaction)
            .await?;
        let publication = sqlx::query(
            "UPDATE exam_versions SET status = 'published', reviewed_at = clock_timestamp(), reviewed_by = 1 WHERE id = 1",
        )
        .execute(&mut contender);
        tokio::pin!(publication);
        assert!(
            tokio::time::timeout(Duration::from_millis(150), &mut publication)
                .await
                .is_err()
        );
        transaction.commit().await?;
        let error = publication
            .await
            .expect_err("The exam lost its last question before publication");
        assert!(error.to_string().contains("Exam must contain questions"));
    }

    let status: String = sqlx::query_scalar("SELECT status FROM exam_versions WHERE id = 1")
        .fetch_one(&mut writer)
        .await?;
    assert_eq!(status, "pending_review");
    save_before_submit(&mut writer, &mut contender).await
}

async fn save_before_submit(writer: &mut PgConnection, contender: &mut PgConnection) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(
        "INSERT INTO exam_questions (exam_version_id, question_version_id, position) VALUES (1, 1, 1);
         UPDATE exam_versions SET status = 'published', reviewed_at = clock_timestamp(), reviewed_by = 1 WHERE id = 1;
         UPDATE exams SET public_code = 'ATLAST01', published_version_id = 1, is_open = true WHERE id = 1;
         INSERT INTO exam_attempts (exam_version_id, participant_name, token_hash)
         VALUES (1, 'Thí sinh', decode(repeat('ff', 32), 'hex'));",
    )
    .execute(&mut *writer)
    .await?;
    let mut transaction = writer.begin().await?;
    sqlx::query(
        "INSERT INTO attempt_answers (attempt_id, exam_question_id, selected_option_id)
         SELECT a.id, eq.id, qo.id FROM exam_attempts a
         JOIN exam_questions eq ON eq.exam_version_id = a.exam_version_id
         JOIN question_options qo ON qo.question_version_id = eq.question_version_id AND qo.is_correct",
    )
    .execute(&mut *transaction)
    .await?;
    let submit = sqlx::query("UPDATE exam_attempts SET status = 'submitted' WHERE id = 1").execute(contender);
    tokio::pin!(submit);
    assert!(
        tokio::time::timeout(Duration::from_millis(150), &mut submit)
            .await
            .is_err()
    );
    transaction.commit().await?;
    assert_eq!(submit.await?.rows_affected(), 1);
    let score: String = sqlx::query_scalar("SELECT score_10::text FROM v_attempt_results WHERE attempt_id = 1")
        .fetch_one(writer)
        .await?;
    assert_eq!(score, "10.00");
    Ok(())
}
