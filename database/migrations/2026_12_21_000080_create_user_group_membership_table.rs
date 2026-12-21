use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "user_group_membership" (
  "group_id" varchar(36) NOT NULL,
  "user_id" varchar(36) NOT NULL,
  PRIMARY KEY ("group_id", "user_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_user_group_mapping" ON "user_group_membership" USING BTREE ("user_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "user_group_membership" ADD CONSTRAINT "fk_user_group_user" FOREIGN KEY ("user_id") REFERENCES "user_entity" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
