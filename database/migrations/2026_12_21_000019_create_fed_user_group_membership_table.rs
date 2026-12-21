use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "fed_user_group_membership" (
  "group_id" varchar(36) NOT NULL,
  "user_id" varchar(255) NOT NULL,
  "realm_id" varchar(36) NOT NULL,
  "storage_provider_id" varchar(36),
  PRIMARY KEY ("group_id", "user_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_group_membership" ON "fed_user_group_membership" USING BTREE ("user_id", "group_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fu_group_membership_ru" ON "fed_user_group_membership" USING BTREE ("realm_id", "user_id")"#,
    )
    .statement()
    .await?;

    Ok(())
}
