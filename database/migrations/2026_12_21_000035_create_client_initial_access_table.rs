use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client_initial_access" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "realm_id" varchar(36) NOT NULL,
  "timestamp" integer,
  "expiration" integer,
  "count" integer,
  "remaining_count" integer
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_client_init_acc_realm" ON "client_initial_access" USING BTREE ("realm_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "client_initial_access" ADD CONSTRAINT "fk_client_init_acc_realm" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
