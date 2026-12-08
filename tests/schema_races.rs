use std::time::Duration;

use laravel::db::sqlx::{self, AssertSqlSafe, Connection, PgConnection, postgres::PgConnectOptions};

#[tokio::test]
async fn postgres_serializes_sealing_and_publication_against_child_writes() -> Result<(), sqlx::Error> {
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

    let status: String = sqlx::query_scalar("SELECT status FROM exam_versions WHERE id = 1")
        .fetch_one(&mut writer)
        .await?;
    assert_eq!(status, "pending_review");
    Ok(())
}
