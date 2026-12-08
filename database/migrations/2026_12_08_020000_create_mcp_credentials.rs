use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.query(
        "CREATE TABLE mcp_credentials (
            connection_id bigint PRIMARY KEY REFERENCES mcp_connections(id),
            token_hash bytea NOT NULL UNIQUE CHECK (octet_length(token_hash) = 32),
            allow_write boolean NOT NULL,
            allow_submit boolean NOT NULL,
            expires_at timestamptz NOT NULL
        )"
    ).unprepared().await?;
    Ok(())
}
