use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client_session" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "client_id" varchar(36),
  "redirect_uri" varchar(255),
  "state" varchar(255),
  "timestamp" integer,
  "session_id" varchar(36),
  "auth_method" varchar(255),
  "realm_id" varchar(255),
  "auth_user_id" varchar(36),
  "current_action" varchar(36)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_client_session_session" ON "client_session" USING BTREE ("session_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "client_session" ADD CONSTRAINT "fk_b4ao2vcvat6ukau74wbwtfqo1" FOREIGN KEY ("session_id") REFERENCES "user_session" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
