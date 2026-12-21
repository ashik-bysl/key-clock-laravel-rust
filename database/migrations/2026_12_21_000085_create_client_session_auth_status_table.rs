use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client_session_auth_status" (
  "authenticator" varchar(36) NOT NULL,
  "status" integer,
  "client_session" varchar(36) NOT NULL,
  PRIMARY KEY ("client_session", "authenticator")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "client_session_auth_status" ADD CONSTRAINT "auth_status_constraint" FOREIGN KEY ("client_session") REFERENCES "client_session" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
