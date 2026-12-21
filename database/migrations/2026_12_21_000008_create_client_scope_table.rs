use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client_scope" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "name" varchar(255),
  "realm_id" varchar(36),
  "description" varchar(255),
  "protocol" varchar(255)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "uk_cli_scope" ON "client_scope" ("realm_id", "name")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_realm_clscope" ON "client_scope" USING BTREE ("realm_id")"#,
    )
    .statement()
    .await?;

    Ok(())
}
