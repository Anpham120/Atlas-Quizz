use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE join_receipts (
            exam_id bigint NOT NULL REFERENCES exams(id),
            nonce_hash bytea NOT NULL CHECK (octet_length(nonce_hash) = 32),
            payload_hash bytea NOT NULL CHECK (octet_length(payload_hash) = 32),
            attempt_id bigint NOT NULL UNIQUE REFERENCES exam_attempts(id),
            PRIMARY KEY (exam_id, nonce_hash)
        )"
    ).unprepared().await?;
    Ok(())
}
