use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "user_attribute" (
  "name" varchar(255) NOT NULL,
  "value" varchar(255),
  "user_id" varchar(36) NOT NULL,
  "id" varchar(36) PRIMARY KEY NOT NULL DEFAULT 'sybase-needs-something-here'
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_user_attribute" ON "user_attribute" USING BTREE ("user_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_user_attribute_name" ON "user_attribute" USING BTREE ("name", "value")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "user_attribute" ADD CONSTRAINT "fk_5hrm2vlf9ql5fu043kqepovbr" FOREIGN KEY ("user_id") REFERENCES "user_entity" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
