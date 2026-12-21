use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "fed_user_role_mapping" (
  "role_id" varchar(36) NOT NULL,
  "user_id" varchar(255) NOT NULL,
  "realm_id" varchar(36) NOT NULL,
  "storage_provider_id" varchar(36),
  PRIMARY KEY ("role_id", "user_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_role_mapping" ON "fed_user_role_mapping" USING BTREE ("user_id", "role_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_role_mapping_ru" ON "fed_user_role_mapping" USING BTREE ("realm_id", "user_id")"#,
    )
    .statement()
    .await?;

    Ok(())
}
