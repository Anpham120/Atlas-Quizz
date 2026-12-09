use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "ALTER TABLE mcp_connections
            ADD COLUMN oauth_subject text CHECK (length(oauth_subject) BETWEEN 1 AND 255),
            ADD COLUMN oauth_client_id text CHECK (length(oauth_client_id) BETWEEN 1 AND 255),
            ADD COLUMN oauth_allow_write boolean NOT NULL DEFAULT false,
            ADD COLUMN oauth_allow_submit boolean NOT NULL DEFAULT false,
            ADD CONSTRAINT mcp_oauth_identity_pair CHECK ((oauth_subject IS NULL) = (oauth_client_id IS NULL))",
    )
    .unprepared()
    .await?;
    tx.query(
        "CREATE UNIQUE INDEX mcp_active_oauth_identity ON mcp_connections (oauth_subject, oauth_client_id)
         WHERE revoked_at IS NULL AND oauth_subject IS NOT NULL",
    )
    .unprepared()
    .await?;
    Ok(())
}
