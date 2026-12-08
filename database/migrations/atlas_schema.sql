-- Atlas Quizz v1.0 - PostgreSQL schema (fresh database)
-- Execute with a migration role; the application must not own these objects.
-- No optional PostgreSQL extensions are required.
-- This is a reference migration, not a complete application or OAuth server.

-- 1. Identity and external MCP connection metadata
CREATE TABLE admin_accounts (
    id smallint PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    username text NOT NULL UNIQUE CHECK (btrim(username) <> ''),
    password_hash text NOT NULL CHECK (password_hash LIKE '$argon2id$%'),
    created_at timestamptz NOT NULL DEFAULT now()
);

-- Authorization server/SDK owns OAuth credentials and grants. This table only
-- identifies an authorized connection and provides application-level revocation.
CREATE TABLE mcp_connections (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    admin_id smallint NOT NULL REFERENCES admin_accounts(id),
    label text NOT NULL CHECK (btrim(label) <> ''),
    created_at timestamptz NOT NULL DEFAULT now(),
    revoked_at timestamptz
);

-- 2. Normalized question bank and immutable versions
CREATE TABLE questions (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    current_version_id bigint,
    created_at timestamptz NOT NULL DEFAULT now(),
    archived_at timestamptz
);

CREATE TABLE question_versions (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    question_id bigint NOT NULL REFERENCES questions(id),
    version_no integer NOT NULL CHECK (version_no > 0),
    question_type text NOT NULL DEFAULT 'single_choice'
        CHECK (question_type = 'single_choice'),
    content text NOT NULL CHECK (btrim(content) <> ''),
    explanation text,
    created_at timestamptz NOT NULL DEFAULT now(),
    sealed_at timestamptz,
    UNIQUE (question_id, version_no),
    UNIQUE (question_id, id)
);

ALTER TABLE questions ADD CONSTRAINT questions_current_version_fk
    FOREIGN KEY (id, current_version_id)
    REFERENCES question_versions(question_id, id);

CREATE TABLE question_options (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    question_version_id bigint NOT NULL REFERENCES question_versions(id),
    position smallint NOT NULL CHECK (position BETWEEN 1 AND 4),
    content text NOT NULL CHECK (btrim(content) <> ''),
    is_correct boolean NOT NULL DEFAULT false,
    UNIQUE (question_version_id, position)
);

-- At most one correct option; sealing also checks exactly four and exactly one.
CREATE UNIQUE INDEX question_options_single_key_idx
    ON question_options(question_version_id) WHERE is_correct;
CREATE INDEX questions_bank_idx ON questions(id DESC)
    WHERE current_version_id IS NOT NULL AND archived_at IS NULL;

CREATE FUNCTION guard_question_version() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE n integer; correct_n integer;
BEGIN
    IF TG_OP = 'INSERT' THEN
        IF NEW.sealed_at IS NOT NULL THEN RAISE EXCEPTION 'Insert unsealed version first'; END IF;
        RETURN NEW;
    END IF;
    IF OLD.sealed_at IS NOT NULL THEN RAISE EXCEPTION 'Question version is immutable'; END IF;
    IF TG_OP = 'DELETE' THEN RETURN OLD; END IF;
    IF (NEW.id, NEW.question_id, NEW.version_no) IS DISTINCT FROM
       (OLD.id, OLD.question_id, OLD.version_no) THEN
        RAISE EXCEPTION 'Question version identity cannot change';
    END IF;
    IF NEW.sealed_at IS NOT NULL THEN
        SELECT count(*)::integer, (count(*) FILTER (WHERE is_correct))::integer
        INTO n, correct_n FROM question_options WHERE question_version_id = OLD.id;
        IF n <> 4 OR correct_n <> 1 THEN
            RAISE EXCEPTION 'A sealed question requires four options and one correct option';
        END IF;
        NEW.sealed_at := clock_timestamp();
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER question_version_guard BEFORE INSERT OR UPDATE OR DELETE ON question_versions
    FOR EACH ROW EXECUTE FUNCTION guard_question_version();

CREATE FUNCTION guard_question_option() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE qid bigint; sealed timestamptz;
BEGIN
    IF TG_OP = 'UPDATE' AND (NEW.id, NEW.question_version_id) IS DISTINCT FROM
       (OLD.id, OLD.question_version_id) THEN RAISE EXCEPTION 'Option identity cannot change'; END IF;
    IF TG_OP = 'DELETE' THEN qid := OLD.question_version_id;
    ELSE qid := NEW.question_version_id; END IF;
    SELECT sealed_at INTO sealed FROM question_versions WHERE id = qid FOR UPDATE;
    IF NOT FOUND THEN RAISE EXCEPTION 'Question version not found'; END IF;
    IF sealed IS NOT NULL THEN RAISE EXCEPTION 'Options of sealed version are immutable'; END IF;
    IF TG_OP = 'DELETE' THEN RETURN OLD; END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER question_option_guard BEFORE INSERT OR UPDATE OR DELETE ON question_options
    FOR EACH ROW EXECUTE FUNCTION guard_question_option();

CREATE FUNCTION guard_bank_pointer() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF NEW.current_version_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM question_versions v
        WHERE v.id = NEW.current_version_id AND v.question_id = NEW.id AND v.sealed_at IS NOT NULL
    ) THEN RAISE EXCEPTION 'Bank must reference a sealed version of this question'; END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER bank_pointer_guard BEFORE INSERT OR UPDATE OF current_version_id ON questions
    FOR EACH ROW EXECUTE FUNCTION guard_bank_pointer();

-- 3. Stable exam identity, versioned content/settings, and moderation
CREATE TABLE exams (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    public_code varchar(8) UNIQUE,
    published_version_id bigint,
    is_open boolean NOT NULL DEFAULT false,
    created_at timestamptz NOT NULL DEFAULT now(),
    CHECK (public_code IS NULL OR public_code ~ '^[A-Za-z0-9]{6,8}$'),
    CHECK ((public_code IS NULL) = (published_version_id IS NULL)),
    CHECK (NOT is_open OR published_version_id IS NOT NULL)
);

CREATE TABLE exam_versions (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    exam_id bigint NOT NULL REFERENCES exams(id),
    version_no integer NOT NULL CHECK (version_no > 0),
    title text NOT NULL CHECK (btrim(title) <> ''),
    description text,
    duration_minutes integer NOT NULL DEFAULT 0 CHECK (duration_minutes >= 0),
    password_hash text CHECK (password_hash IS NULL OR password_hash LIKE '$argon2id$%'),
    feedback_mode text NOT NULL DEFAULT 'instant'
        CHECK (feedback_mode IN ('instant', 'after_submit')),
    source_type text NOT NULL DEFAULT 'manual' CHECK (source_type IN ('manual','txt','mcp')),
    mcp_connection_id bigint REFERENCES mcp_connections(id),
    status text NOT NULL DEFAULT 'draft'
        CHECK (status IN ('draft','pending_review','rejected','published')),
    created_at timestamptz NOT NULL DEFAULT now(),
    submitted_at timestamptz,
    reviewed_at timestamptz,
    reviewed_by smallint REFERENCES admin_accounts(id),
    rejection_reason text,
    UNIQUE (exam_id, version_no),
    UNIQUE (exam_id, id),
    CHECK ((source_type = 'mcp') = (mcp_connection_id IS NOT NULL)),
    CHECK ((status = 'draft') = (submitted_at IS NULL)),
    CHECK ((status IN ('published','rejected')) = (reviewed_at IS NOT NULL)),
    CHECK ((reviewed_at IS NULL) = (reviewed_by IS NULL)),
    CHECK ((status = 'rejected') = (rejection_reason IS NOT NULL)),
    CHECK (rejection_reason IS NULL OR btrim(rejection_reason) <> ''),
    CHECK (reviewed_at IS NULL OR reviewed_at >= submitted_at)
);

ALTER TABLE exams ADD CONSTRAINT exams_published_version_fk
    FOREIGN KEY (id, published_version_id) REFERENCES exam_versions(exam_id, id);

CREATE TABLE exam_questions (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    exam_version_id bigint NOT NULL REFERENCES exam_versions(id),
    question_version_id bigint NOT NULL REFERENCES question_versions(id),
    position integer NOT NULL CHECK (position > 0),
    CONSTRAINT exam_questions_position_unique UNIQUE (exam_version_id, position)
        DEFERRABLE INITIALLY IMMEDIATE,
    UNIQUE (exam_version_id, question_version_id)
);
CREATE INDEX exam_questions_question_version_idx ON exam_questions(question_version_id);
CREATE INDEX exam_review_queue_idx ON exam_versions(submitted_at, id) WHERE status = 'pending_review';
CREATE INDEX exams_open_idx ON exams(created_at DESC, id DESC) WHERE is_open;

CREATE FUNCTION guard_exam_version() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'INSERT' THEN
        IF NEW.status <> 'draft' THEN RAISE EXCEPTION 'New exam version must be a draft'; END IF;
        RETURN NEW;
    END IF;
    IF OLD.status IN ('published','rejected') THEN RAISE EXCEPTION 'Finalized exam version is immutable'; END IF;
    IF TG_OP = 'DELETE' THEN RETURN OLD; END IF;
    IF (NEW.id, NEW.exam_id, NEW.version_no, NEW.source_type, NEW.mcp_connection_id) IS DISTINCT FROM
       (OLD.id, OLD.exam_id, OLD.version_no, OLD.source_type, OLD.mcp_connection_id) THEN
        RAISE EXCEPTION 'Exam version identity/source cannot change';
    END IF;
    IF NEW.status <> OLD.status AND NOT (
        (OLD.status = 'draft' AND NEW.status = 'pending_review') OR
        (OLD.status = 'pending_review' AND NEW.status IN ('published','rejected'))
    ) THEN RAISE EXCEPTION 'Invalid exam version status transition'; END IF;
    IF NEW.status IN ('pending_review','published') THEN
        IF NOT EXISTS (SELECT 1 FROM exam_questions WHERE exam_version_id = NEW.id) THEN
            RAISE EXCEPTION 'Exam must contain questions';
        END IF;
        IF EXISTS (
            SELECT 1 FROM exam_questions eq JOIN question_versions qv ON qv.id = eq.question_version_id
            WHERE eq.exam_version_id = NEW.id GROUP BY qv.question_id HAVING count(*) > 1
        ) THEN RAISE EXCEPTION 'Exam contains multiple versions of the same question'; END IF;
    END IF;
    IF NEW.status = 'published' AND NEW.feedback_mode = 'instant' AND EXISTS (
        SELECT 1 FROM exam_questions eq JOIN question_versions qv ON qv.id = eq.question_version_id
        WHERE eq.exam_version_id = NEW.id AND nullif(btrim(qv.explanation), '') IS NULL
    ) THEN RAISE EXCEPTION 'Instant feedback requires an explanation for every question'; END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER exam_version_guard BEFORE INSERT OR UPDATE OR DELETE ON exam_versions
    FOR EACH ROW EXECUTE FUNCTION guard_exam_version();

CREATE FUNCTION guard_exam_question() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE eid bigint; state text; qid bigint;
BEGIN
    IF TG_OP = 'UPDATE' AND (NEW.id, NEW.exam_version_id) IS DISTINCT FROM
       (OLD.id, OLD.exam_version_id) THEN RAISE EXCEPTION 'Exam question identity cannot change'; END IF;
    IF TG_OP = 'DELETE' THEN eid := OLD.exam_version_id; ELSE eid := NEW.exam_version_id; END IF;
    SELECT status INTO state FROM exam_versions WHERE id = eid FOR UPDATE;
    IF NOT FOUND OR state NOT IN ('draft','pending_review') THEN RAISE EXCEPTION 'Exam version cannot be edited'; END IF;
    IF TG_OP = 'DELETE' THEN RETURN OLD; END IF;
    SELECT question_id INTO qid FROM question_versions
    WHERE id = NEW.question_version_id AND sealed_at IS NOT NULL;
    IF NOT FOUND THEN RAISE EXCEPTION 'Exam must reference sealed questions'; END IF;
    IF EXISTS (
        SELECT 1 FROM exam_questions eq JOIN question_versions qv ON qv.id = eq.question_version_id
        WHERE eq.exam_version_id = eid AND qv.question_id = qid AND eq.id <> NEW.id
    ) THEN RAISE EXCEPTION 'Exam contains multiple versions of the same question'; END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER exam_question_guard BEFORE INSERT OR UPDATE OR DELETE ON exam_questions
    FOR EACH ROW EXECUTE FUNCTION guard_exam_question();

CREATE FUNCTION guard_exam_pointer() RETURNS trigger LANGUAGE plpgsql AS $$
BEGIN
    IF TG_OP = 'UPDATE' AND OLD.public_code IS NOT NULL AND
       NEW.public_code IS DISTINCT FROM OLD.public_code THEN RAISE EXCEPTION 'Public code is immutable'; END IF;
    IF NEW.published_version_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM exam_versions v WHERE v.id = NEW.published_version_id AND v.exam_id = NEW.id AND v.status = 'published'
    ) THEN RAISE EXCEPTION 'Current public version must be published'; END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER exam_pointer_guard BEFORE INSERT OR UPDATE ON exams
    FOR EACH ROW EXECUTE FUNCTION guard_exam_pointer();

-- Import batch ledger. Insert ledger and all accepted questions in ONE transaction.
-- A retried key with a different payload digest must be rejected by the service.
CREATE TABLE import_batches (
    exam_version_id bigint NOT NULL REFERENCES exam_versions(id),
    idempotency_key text NOT NULL CHECK (char_length(idempotency_key) BETWEEN 1 AND 128),
    payload_hash bytea NOT NULL CHECK (octet_length(payload_hash) = 32),
    accepted_count integer NOT NULL CHECK (accepted_count >= 0),
    created_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (exam_version_id, idempotency_key)
);

-- 4. Anonymous attempt sessions and answers
CREATE TABLE exam_attempts (
    id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    exam_version_id bigint NOT NULL REFERENCES exam_versions(id),
    participant_name text NOT NULL CHECK (char_length(btrim(participant_name)) BETWEEN 1 AND 120),
    token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
    status text NOT NULL DEFAULT 'in_progress' CHECK (status IN ('in_progress','submitted','expired')),
    started_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz,
    last_seen_at timestamptz NOT NULL DEFAULT now(),
    finished_at timestamptz,
    CHECK (expires_at IS NULL OR expires_at > started_at),
    CHECK (last_seen_at >= started_at),
    CHECK ((status = 'in_progress') = (finished_at IS NULL)),
    CHECK (finished_at IS NULL OR finished_at >= started_at),
    CHECK (status <> 'expired' OR (expires_at IS NOT NULL AND finished_at = expires_at))
);
CREATE INDEX attempts_version_status_idx ON exam_attempts(exam_version_id, status, id);
CREATE INDEX attempts_expiry_idx ON exam_attempts(expires_at, id)
    WHERE status = 'in_progress' AND expires_at IS NOT NULL;

-- No redundant exam_version_id/question_version_id in answer records.
-- Cross-table membership checks below ensure the option belongs to the question
-- and the question belongs to the exact exam version taken by the participant.
CREATE TABLE attempt_answers (
    attempt_id bigint NOT NULL REFERENCES exam_attempts(id),
    exam_question_id bigint NOT NULL REFERENCES exam_questions(id),
    selected_option_id bigint REFERENCES question_options(id),
    revision bigint NOT NULL DEFAULT 1 CHECK (revision > 0),
    updated_at timestamptz NOT NULL DEFAULT now(),
    confirmed_at timestamptz,
    PRIMARY KEY (attempt_id, exam_question_id),
    CHECK (confirmed_at IS NULL OR selected_option_id IS NOT NULL)
);
CREATE INDEX attempt_answers_question_idx ON attempt_answers(exam_question_id);

CREATE FUNCTION guard_attempt() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE active_version bigint; open_flag boolean; minutes integer; t timestamptz;
BEGIN
    IF TG_OP = 'INSERT' THEN
        -- Application must verify password and authorization BEFORE creating attempt.
        SELECT e.published_version_id, e.is_open, v.duration_minutes
        INTO active_version, open_flag, minutes
        FROM exam_versions v JOIN exams e ON e.id = v.exam_id
        WHERE v.id = NEW.exam_version_id FOR SHARE OF e;
        IF NOT FOUND OR NOT open_flag OR active_version IS DISTINCT FROM NEW.exam_version_id
        THEN RAISE EXCEPTION 'Exam is not open for new attempts'; END IF;
        IF NEW.status <> 'in_progress' THEN RAISE EXCEPTION 'New attempt must be in progress'; END IF;
        t := clock_timestamp();
        NEW.started_at := t; NEW.last_seen_at := t; NEW.finished_at := NULL;
        NEW.participant_name := btrim(NEW.participant_name);
        NEW.expires_at := CASE WHEN minutes = 0 THEN NULL ELSE t + make_interval(mins => minutes) END;
        RETURN NEW;
    END IF;
    IF OLD.status <> 'in_progress' THEN RAISE EXCEPTION 'Finalized attempt is immutable'; END IF;
    IF (NEW.id, NEW.exam_version_id, NEW.participant_name, NEW.token_hash, NEW.started_at, NEW.expires_at)
       IS DISTINCT FROM (OLD.id, OLD.exam_version_id, OLD.participant_name, OLD.token_hash, OLD.started_at, OLD.expires_at)
    THEN RAISE EXCEPTION 'Attempt identity and timing configuration cannot change'; END IF;
    IF NEW.last_seen_at < OLD.last_seen_at THEN RAISE EXCEPTION 'Heartbeat cannot move backwards'; END IF;
    t := clock_timestamp();
    IF NEW.status = 'expired' THEN
        IF OLD.expires_at IS NULL OR t < OLD.expires_at THEN RAISE EXCEPTION 'Attempt has not expired'; END IF;
        NEW.finished_at := OLD.expires_at;
    ELSIF NEW.status = 'submitted' THEN
        IF OLD.expires_at IS NOT NULL AND t >= OLD.expires_at THEN
            NEW.status := 'expired'; NEW.finished_at := OLD.expires_at;
        ELSE NEW.finished_at := t; END IF;
    ELSE NEW.finished_at := NULL;
    END IF;
    RETURN NEW;
END;
$$;
CREATE TRIGGER attempt_guard BEFORE INSERT OR UPDATE ON exam_attempts
    FOR EACH ROW EXECUTE FUNCTION guard_attempt();

CREATE FUNCTION guard_attempt_answer() RETURNS trigger LANGUAGE plpgsql AS $$
DECLARE av bigint; qv bigint; eqv bigint; state text; deadline timestamptz; mode text; t timestamptz;
BEGIN
    IF TG_OP = 'DELETE' THEN RAISE EXCEPTION 'Clear an unconfirmed answer by setting its option to NULL'; END IF;
    IF TG_OP = 'UPDATE' THEN
        IF (NEW.attempt_id, NEW.exam_question_id) IS DISTINCT FROM (OLD.attempt_id, OLD.exam_question_id)
        THEN RAISE EXCEPTION 'Answer identity cannot change'; END IF;
        IF OLD.confirmed_at IS NOT NULL THEN RAISE EXCEPTION 'Confirmed answer is immutable'; END IF;
        IF NEW.revision <= OLD.revision THEN RAISE EXCEPTION 'Stale answer revision'; END IF;
    END IF;
    SELECT exam_version_id, status, expires_at INTO av, state, deadline
    FROM exam_attempts WHERE id = NEW.attempt_id FOR UPDATE;
    IF NOT FOUND OR state <> 'in_progress' THEN RAISE EXCEPTION 'Attempt is not active'; END IF;
    t := clock_timestamp();
    IF deadline IS NOT NULL AND t >= deadline THEN RAISE EXCEPTION 'Attempt has expired'; END IF;
    SELECT eq.exam_version_id, eq.question_version_id, ev.feedback_mode INTO eqv, qv, mode
    FROM exam_questions eq JOIN exam_versions ev ON ev.id = eq.exam_version_id WHERE eq.id = NEW.exam_question_id;
    IF NOT FOUND OR eqv <> av THEN RAISE EXCEPTION 'Question does not belong to this attempt'; END IF;
    IF NEW.selected_option_id IS NOT NULL AND NOT EXISTS (
        SELECT 1 FROM question_options WHERE id = NEW.selected_option_id AND question_version_id = qv
    ) THEN RAISE EXCEPTION 'Selected option does not belong to the question'; END IF;
    IF NEW.confirmed_at IS NOT NULL THEN
        IF mode <> 'instant' OR NEW.selected_option_id IS NULL THEN RAISE EXCEPTION 'Invalid answer confirmation'; END IF;
        NEW.confirmed_at := t;
    END IF;
    NEW.updated_at := t;
    RETURN NEW;
END;
$$;
CREATE TRIGGER attempt_answer_guard BEFORE INSERT OR UPDATE OR DELETE ON attempt_answers
    FOR EACH ROW EXECUTE FUNCTION guard_attempt_answer();

-- 5. Read models: no duplicated correctness flags or stored aggregate scores.
-- Internal views: never grant guest clients direct database/view access.
CREATE VIEW v_attempt_question_review AS
SELECT a.id AS attempt_id, eq.id AS exam_question_id, eq.position,
       qv.id AS question_version_id, qv.content, qv.explanation,
       aa.selected_option_id, correct.id AS correct_option_id,
       aa.confirmed_at,
       CASE WHEN aa.selected_option_id IS NULL THEN 'unanswered'
            WHEN chosen.is_correct THEN 'correct' ELSE 'incorrect' END AS answer_status
FROM exam_attempts a
JOIN exam_questions eq ON eq.exam_version_id = a.exam_version_id
JOIN question_versions qv ON qv.id = eq.question_version_id
JOIN question_options correct ON correct.question_version_id = qv.id AND correct.is_correct
LEFT JOIN attempt_answers aa ON aa.attempt_id = a.id AND aa.exam_question_id = eq.id
LEFT JOIN question_options chosen ON chosen.id = aa.selected_option_id;

CREATE VIEW v_attempt_results AS
WITH counts AS (
    SELECT a.id AS attempt_id, a.exam_version_id, a.participant_name,
           a.started_at, a.finished_at, a.status,
           count(eq.id)::bigint AS total_questions,
           (count(*) FILTER (WHERE chosen.is_correct))::bigint AS correct_count,
           (count(*) FILTER (WHERE aa.selected_option_id IS NOT NULL AND NOT chosen.is_correct))::bigint AS incorrect_count,
           (count(*) FILTER (WHERE aa.selected_option_id IS NULL))::bigint AS unanswered_count
    FROM exam_attempts a
    JOIN exam_questions eq ON eq.exam_version_id = a.exam_version_id
    LEFT JOIN attempt_answers aa ON aa.attempt_id = a.id AND aa.exam_question_id = eq.id
    LEFT JOIN question_options chosen ON chosen.id = aa.selected_option_id
    WHERE a.status IN ('submitted','expired')
    GROUP BY a.id
)
SELECT counts.*, round(10.0 * correct_count / nullif(total_questions,0), 2) AS score_10,
       floor(extract(epoch FROM (finished_at - started_at)))::bigint AS elapsed_seconds
FROM counts;

CREATE VIEW v_exam_leaderboard AS
SELECT r.*, rank() OVER (PARTITION BY exam_version_id ORDER BY correct_count DESC, elapsed_seconds ASC) AS rank
FROM v_attempt_results r;
