use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE exam_versions
            ADD COLUMN advance_seconds integer NOT NULL DEFAULT 3 CHECK (advance_seconds BETWEEN 0 AND 30)",
    )
    .unprepared()
    .await?;
    Ok(())
}
