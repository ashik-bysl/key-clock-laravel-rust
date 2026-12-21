use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "admin_event_entity" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "admin_event_time" bigint,
  "realm_id" varchar(255),
  "operation_type" varchar(255),
  "auth_realm_id" varchar(255),
  "auth_client_id" varchar(255),
  "auth_user_id" varchar(255),
  "ip_address" varchar(255),
  "resource_path" varchar(2550),
  "representation" text,
  "error" varchar(255),
  "resource_type" varchar(64)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_admin_event_time" ON "admin_event_entity" USING BTREE ("realm_id", "admin_event_time")"#,
    )
    .statement()
    .await?;

    Ok(())
}
