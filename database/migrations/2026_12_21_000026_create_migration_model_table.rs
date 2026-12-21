use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "migration_model" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "version" varchar(36),
  "update_time" bigint NOT NULL DEFAULT 0
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_update_time" ON "migration_model" USING BTREE ("update_time")"#,
    )
    .statement()
    .await?;

    Ok(())
}
