use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn question_sealing_and_bank_pointers_enforce_integrity(_app: Application) -> laravel::Result<()> {
    let question = db::query!("INSERT INTO questions DEFAULT VALUES RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap();
    let other = db::query!("INSERT INTO questions DEFAULT VALUES RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap();
    let version = new_version(question, 1, Some("Giải thích")).await?;
    let second = sealed_version(question, 2, Some("Giải thích sửa")).await?;

    let invalid_pointer = db::transaction(async |_| {
        db::query!("UPDATE questions SET current_version_id = {version} WHERE id = {question}")
            .update()
            .await
    })
    .await;
    rejects(invalid_pointer, "Bank must reference a sealed version");
    let too_few = db::transaction(async |_| seal(version).await).await;
    rejects(too_few, "requires four options and one correct option");

    for position in 1_i16..=4 {
        db::query!(
            "INSERT INTO question_options (question_version_id, position, content)
                    VALUES ({version}, {position}, 'Lựa chọn')"
        )
        .insert()
        .await?;
    }
    rejects(
        db::transaction(async |_| seal(version).await).await,
        "requires four options and one correct option",
    );
    db::query!("UPDATE question_options SET is_correct = true WHERE question_version_id = {version} AND position = 1")
        .update()
        .await?;
    let duplicate_key = db::transaction(async |_| {
        db::query!(
            "UPDATE question_options SET is_correct = true WHERE question_version_id = {version} AND position = 2"
        )
        .update()
        .await
    })
    .await;
    rejects(duplicate_key, "question_options_single_key_idx");
    seal(version).await?;

    let wrong_parent = db::transaction(async |_| {
        db::query!("UPDATE questions SET current_version_id = {version} WHERE id = {other}")
            .update()
            .await
    })
    .await;
    rejects(wrong_parent, "Bank must reference a sealed version");
    db::query!("UPDATE questions SET current_version_id = {second} WHERE id = {question}")
        .update()
        .await?;
    rejects(
        db::transaction(async |_| {
            db::query!("UPDATE question_options SET content = 'Sửa' WHERE question_version_id = {version}")
                .update()
                .await
        })
        .await,
        "Options of sealed version are immutable",
    );
    rejects(
        db::transaction(async |_| {
            db::query!("UPDATE question_versions SET explanation = 'Sửa' WHERE id = {version}")
                .update()
                .await
        })
        .await,
        "Question version is immutable",
    );

    let (_, draft) = new_exam("instant", 0).await?;
    attach(draft, version, 1).await?;
    rejects(
        db::transaction(async |_| attach(draft, second, 2).await).await,
        "multiple versions of the same question",
    );
    Ok(())
}

#[laravel::test]
async fn publication_attempts_and_results_preserve_versions(_app: Application) -> laravel::Result<()> {
    assert!(app::actions::identity::bootstrap("schema-teacher", "schema-test-passphrase".to_owned()).await?);
    let (exam, draft) = new_exam("instant", 0).await?;
    let (_, other_draft) = new_exam("after_submit", 2).await?;
    rejects(
        db::transaction(async |_| submit_for_review(draft).await).await,
        "Exam must contain questions",
    );

    let question = db::query!("INSERT INTO questions DEFAULT VALUES RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap();
    let missing = sealed_version(question, 1, None).await?;
    attach(draft, missing, 1).await?;
    submit_for_review(draft).await?;
    rejects(
        db::transaction(async |_| approve(draft).await).await,
        "requires an explanation",
    );
    let wrong_pointer = db::transaction(async |_| {
        db::query!("UPDATE exams SET published_version_id = {other_draft}, public_code = 'WRONGPTR' WHERE id = {exam}")
            .update()
            .await
    })
    .await;
    rejects(wrong_pointer, "Current public version must be published");

    let version = sealed_version(question, 2, Some("Giải thích")).await?;
    db::query!("UPDATE exam_questions SET question_version_id = {version} WHERE exam_version_id = {draft}")
        .update()
        .await?;
    let mut question_ids = db::query!("SELECT id FROM exam_questions WHERE exam_version_id = {draft}")
        .select_as::<i64>()
        .await?;
    for position in 2..=3 {
        let q = db::query!("INSERT INTO questions DEFAULT VALUES RETURNING id")
            .scalar::<i64>()
            .await?
            .unwrap();
        let v = sealed_version(q, 1, Some("Giải thích")).await?;
        question_ids.push(attach(draft, v, position).await?);
    }

    let (other_exam, timed) = new_exam("after_submit", 2).await?;
    let timed_question = attach(timed, missing, 1).await?;
    submit_for_review(timed).await?;
    publish(other_exam, timed, "TIME0001").await?;

    rejects(
        db::transaction(async |_| {
            approve(draft).await?;
            set_pointer(exam, draft, "TIME0001").await
        })
        .await,
        "exams_public_code_key",
    );
    assert_eq!(
        db::query!("SELECT status FROM exam_versions WHERE id = {draft}")
            .scalar::<String>()
            .await?
            .as_deref(),
        Some("pending_review")
    );
    publish(exam, draft, "OPEN0001").await?;

    rejects(
        db::transaction(async |_| {
            db::query!("UPDATE exam_questions SET position = 4 WHERE exam_version_id = {draft}")
                .update()
                .await
        })
        .await,
        "Exam version cannot be edited",
    );
    rejects(
        db::transaction(async |_| {
            db::query!("UPDATE exams SET public_code = 'NEW00001' WHERE id = {exam}")
                .update()
                .await
        })
        .await,
        "Public code is immutable",
    );

    let attempt = start(draft, 1).await?;
    let timed_attempt = start(timed, 2).await?;
    let deadline_check = db::query!(
        "SELECT expires_at - started_at = interval '2 minutes' FROM exam_attempts WHERE id = {timed_attempt}"
    )
    .scalar::<bool>()
    .await?;
    assert_eq!(deadline_check, Some(true));
    assert_eq!(
        db::query!("SELECT expires_at IS NULL FROM exam_attempts WHERE id = {attempt}")
            .scalar::<bool>()
            .await?,
        Some(true)
    );
    let correct = option(question_ids[0], true).await?;
    let wrong = option(question_ids[1], false).await?;
    let untimed_answer = question_ids[0];
    let timed_option = option(timed_question, true).await?;

    rejects(
        db::transaction(async |_| answer(attempt, timed_question, timed_option, false).await).await,
        "Question does not belong",
    );
    rejects(
        db::transaction(async |_| answer(attempt, untimed_answer, timed_option, false).await).await,
        "Selected option does not belong",
    );
    rejects(
        db::transaction(async |_| answer(timed_attempt, timed_question, timed_option, true).await).await,
        "Invalid answer confirmation",
    );

    answer(attempt, question_ids[0], correct, true).await?;
    answer(attempt, question_ids[1], wrong, false).await?;
    let editable = question_ids[1];
    rejects(
        db::transaction(async |_| {
            db::query!(
                "UPDATE attempt_answers SET revision = 1 WHERE attempt_id = {attempt} AND exam_question_id = {editable}"
            )
            .update()
            .await
        })
        .await,
        "Stale answer revision",
    );
    rejects(db::transaction(async |_| {
        db::query!("UPDATE attempt_answers SET revision = 2 WHERE attempt_id = {attempt} AND exam_question_id = {untimed_answer}")
            .update().await
    }).await, "Confirmed answer is immutable");

    db::query!("UPDATE exams SET is_open = false WHERE id = {exam}")
        .update()
        .await?;
    rejects(
        db::transaction(async |_| start(draft, 3).await).await,
        "Exam is not open",
    );
    assert_eq!(
        db::query!("SELECT count(*) FROM v_attempt_results WHERE attempt_id = {attempt}")
            .scalar::<i64>()
            .await?,
        Some(0)
    );
    db::query!("UPDATE exam_attempts SET status = 'submitted' WHERE id = {attempt}")
        .update()
        .await?;

    let summary = db::query!(
        "SELECT concat_ws('/', correct_count, incorrect_count, unanswered_count, score_10)
         FROM v_attempt_results WHERE attempt_id = {attempt}"
    )
    .scalar::<String>()
    .await?;
    assert_eq!(summary.as_deref(), Some("1/1/1/3.33"));
    let statuses = db::query!(
        "SELECT answer_status FROM v_attempt_question_review WHERE attempt_id = {attempt} ORDER BY position"
    )
    .select_as::<String>()
    .await?;
    assert_eq!(statuses, ["correct", "incorrect", "unanswered"]);
    assert_eq!(
        db::query!("SELECT rank FROM v_exam_leaderboard WHERE attempt_id = {attempt}")
            .scalar::<i64>()
            .await?,
        Some(1)
    );

    let unanswered = question_ids[2];
    let last_option = option(unanswered, true).await?;
    rejects(
        db::transaction(async |_| answer(attempt, unanswered, last_option, false).await).await,
        "Attempt is not active",
    );
    Ok(())
}

async fn new_version(question: i64, number: i32, explanation: Option<&str>) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO question_versions (question_id, version_no, content, explanation)
                  VALUES ({question}, {number}, 'Câu hỏi', {explanation}) RETURNING id"
    )
    .scalar()
    .await?
    .unwrap())
}

async fn sealed_version(question: i64, number: i32, explanation: Option<&str>) -> laravel::Result<i64> {
    let version = new_version(question, number, explanation).await?;
    db::query!(
        "INSERT INTO question_options (question_version_id, position, content, is_correct)
                SELECT {version}, n, 'Lựa chọn ' || n, n = 1 FROM generate_series(1, 4) n"
    )
    .insert()
    .await?;
    seal(version).await?;
    Ok(version)
}

async fn seal(version: i64) -> laravel::Result<u64> {
    db::query!("UPDATE question_versions SET sealed_at = now() WHERE id = {version}")
        .update()
        .await
}

async fn new_exam(mode: &str, duration: i32) -> laravel::Result<(i64, i64)> {
    let exam = db::query!("INSERT INTO exams DEFAULT VALUES RETURNING id")
        .scalar::<i64>()
        .await?
        .unwrap();
    let draft = db::query!(
        "INSERT INTO exam_versions (exam_id, version_no, title, feedback_mode, duration_minutes)
                           VALUES ({exam}, 1, 'Đề thi', {mode}, {duration}) RETURNING id"
    )
    .scalar()
    .await?
    .unwrap();
    Ok((exam, draft))
}

async fn attach(draft: i64, version: i64, position: i32) -> laravel::Result<i64> {
    Ok(db::query!(
        "INSERT INTO exam_questions (exam_version_id, question_version_id, position)
                   VALUES ({draft}, {version}, {position}) RETURNING id"
    )
    .scalar()
    .await?
    .unwrap())
}

async fn submit_for_review(draft: i64) -> laravel::Result<u64> {
    db::query!(
        "UPDATE exam_versions SET status = 'pending_review', submitted_at = clock_timestamp()
                WHERE id = {draft}"
    )
    .update()
    .await
}

async fn approve(draft: i64) -> laravel::Result<u64> {
    db::query!(
        "UPDATE exam_versions SET status = 'published', reviewed_at = clock_timestamp(), reviewed_by = 1
                WHERE id = {draft}"
    )
    .update()
    .await
}

async fn set_pointer(exam: i64, draft: i64, code: &str) -> laravel::Result<u64> {
    db::query!(
        "UPDATE exams SET public_code = {code}, published_version_id = {draft}, is_open = true WHERE id = {exam}"
    )
    .update()
    .await
}

async fn publish(exam: i64, draft: i64, code: &str) -> laravel::Result<()> {
    db::transaction(async |_| {
        approve(draft).await?;
        set_pointer(exam, draft, code).await?;
        Ok(())
    })
    .await
}

async fn start(draft: i64, fixture: u8) -> laravel::Result<i64> {
    let digest = vec![fixture; 32];
    Ok(db::query!(
        "INSERT INTO exam_attempts (exam_version_id, participant_name, token_hash)
                  VALUES ({draft}, 'Thí sinh thử', {digest}) RETURNING id"
    )
    .scalar()
    .await?
    .unwrap())
}

async fn option(question: i64, is_correct: bool) -> laravel::Result<i64> {
    Ok(db::query!(
        "SELECT qo.id FROM question_options qo JOIN exam_questions eq
                    ON eq.question_version_id = qo.question_version_id
                    WHERE eq.id = {question} AND qo.is_correct = {is_correct} ORDER BY qo.position LIMIT 1"
    )
    .scalar()
    .await?
    .unwrap())
}

async fn answer(attempt: i64, question: i64, option: i64, confirm: bool) -> laravel::Result<()> {
    db::query!(
        "INSERT INTO attempt_answers (attempt_id, exam_question_id, selected_option_id, confirmed_at)
                VALUES ({attempt}, {question}, {option}, CASE WHEN {confirm} THEN clock_timestamp() END)"
    )
    .insert()
    .await?;
    Ok(())
}

fn rejects<T: std::fmt::Debug>(result: laravel::Result<T>, expected: &str) {
    let error = result.expect_err("PostgreSQL must reject the write");
    assert!(
        format!("{error:?}").contains(expected),
        "expected {expected}, got {error:?}"
    );
}
