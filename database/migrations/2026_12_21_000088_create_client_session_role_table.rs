use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client_session_role" (
  "role_id" varchar(255) NOT NULL,
  "client_session" varchar(36) NOT NULL,
  PRIMARY KEY ("client_session", "role_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "client_session_role" ADD CONSTRAINT "fk_11b7sgqw18i532811v7o2dv76" FOREIGN KEY ("client_session") REFERENCES "client_session" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
