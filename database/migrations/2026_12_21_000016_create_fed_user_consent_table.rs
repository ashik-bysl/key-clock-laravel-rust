use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "fed_user_consent" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "client_id" varchar(255),
  "user_id" varchar(255) NOT NULL,
  "realm_id" varchar(36) NOT NULL,
  "storage_provider_id" varchar(36),
  "created_date" bigint,
  "last_updated_date" bigint,
  "client_storage_provider" varchar(36),
  "external_client_id" varchar(255)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_cnsnt_ext" ON "fed_user_consent" USING BTREE ("user_id", "client_storage_provider", "external_client_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_consent" ON "fed_user_consent" USING BTREE ("user_id", "client_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_consent_ru" ON "fed_user_consent" USING BTREE ("realm_id", "user_id")"#,
    )
    .statement()
    .await?;

    Ok(())
}
