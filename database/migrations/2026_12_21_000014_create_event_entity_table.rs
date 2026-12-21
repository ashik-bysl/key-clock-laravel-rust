use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "event_entity" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "client_id" varchar(255),
  "details_json" varchar(2550),
  "error" varchar(255),
  "ip_address" varchar(255),
  "realm_id" varchar(255),
  "session_id" varchar(255),
  "event_time" bigint,
  "type" varchar(255),
  "user_id" varchar(255),
  "details_json_long_value" text
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_event_time" ON "event_entity" USING BTREE ("realm_id", "event_time")"#,
    )
    .statement()
    .await?;

    Ok(())
}
