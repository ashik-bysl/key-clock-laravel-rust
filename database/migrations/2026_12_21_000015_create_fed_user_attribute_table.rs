use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "fed_user_attribute" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "name" varchar(255) NOT NULL,
  "user_id" varchar(255) NOT NULL,
  "realm_id" varchar(36) NOT NULL,
  "storage_provider_id" varchar(36),
  "value" varchar(2024)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_attribute" ON "fed_user_attribute" USING BTREE ("user_id", "realm_id", "name")"#,
    )
    .statement()
    .await?;

    Ok(())
}
