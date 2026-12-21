use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "user_required_action" (
  "user_id" varchar(36) NOT NULL,
  "required_action" varchar(255) NOT NULL DEFAULT ' ',
  PRIMARY KEY ("required_action", "user_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_user_reqactions" ON "user_required_action" USING BTREE ("user_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "user_required_action" ADD CONSTRAINT "fk_6qj3w1jw9cvafhe19bwsiuvmd" FOREIGN KEY ("user_id") REFERENCES "user_entity" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
