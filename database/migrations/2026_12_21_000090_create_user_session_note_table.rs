use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "user_session_note" (
  "user_session" varchar(36) NOT NULL,
  "name" varchar(255) NOT NULL,
  "value" varchar(2048),
  PRIMARY KEY ("user_session", "name")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "user_session_note" ADD CONSTRAINT "fk5edfb00ff51d3472" FOREIGN KEY ("user_session") REFERENCES "user_session" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
