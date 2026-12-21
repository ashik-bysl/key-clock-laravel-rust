use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "fed_user_required_action" (
  "required_action" varchar(255) NOT NULL DEFAULT ' ',
  "user_id" varchar(255) NOT NULL,
  "realm_id" varchar(36) NOT NULL,
  "storage_provider_id" varchar(36),
  PRIMARY KEY ("required_action", "user_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_required_action" ON "fed_user_required_action" USING BTREE ("user_id", "required_action")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_required_action_ru" ON "fed_user_required_action" USING BTREE ("realm_id", "user_id")"#,
    )
    .statement()
    .await?;

    Ok(())
}
