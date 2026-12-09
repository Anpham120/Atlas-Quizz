\getenv runtime_password ATLAS_ROLE_PASSWORD

BEGIN;

SELECT format('CREATE ROLE atlas_runtime LOGIN PASSWORD %L', :'runtime_password')
WHERE NOT EXISTS (SELECT FROM pg_roles WHERE rolname = 'atlas_runtime') \gexec

GRANT USAGE ON SCHEMA public TO atlas_runtime;
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO atlas_runtime;

GRANT SELECT ON admin_accounts, questions, question_versions, question_options,
    exams, exam_versions, exam_questions, exam_attempts, attempt_answers, import_batches,
    join_receipts, sessions, cache, cache_locks, mcp_connections, mcp_credentials,
    v_attempt_question_review, v_attempt_results, v_exam_leaderboard TO atlas_runtime;
GRANT INSERT, UPDATE ON questions, question_versions, exams, exam_versions,
    exam_attempts, attempt_answers TO atlas_runtime;
GRANT INSERT ON question_options, import_batches, join_receipts TO atlas_runtime;
GRANT INSERT, UPDATE (revoked_at) ON mcp_connections TO atlas_runtime;
GRANT INSERT ON mcp_credentials TO atlas_runtime;
GRANT INSERT, UPDATE, DELETE ON exam_questions, sessions, cache, cache_locks TO atlas_runtime;

COMMIT;
