use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "fed_user_credential" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "salt" bytea,
  "type" varchar(255),
  "created_date" bigint,
  "user_id" varchar(255) NOT NULL,
  "realm_id" varchar(36) NOT NULL,
  "storage_provider_id" varchar(36),
  "user_label" varchar(255),
  "secret_data" text,
  "credential_data" text,
  "priority" integer
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_credential" ON "fed_user_credential" USING BTREE ("user_id", "type")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_credential_ru" ON "fed_user_credential" USING BTREE ("realm_id", "user_id")"#,
    )
    .statement()
    .await?;

    Ok(())
}
