use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client_user_session_note" (
  "name" varchar(255) NOT NULL,
  "value" varchar(2048),
  "client_session" varchar(36) NOT NULL,
  PRIMARY KEY ("client_session", "name")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "client_user_session_note" ADD CONSTRAINT "fk_cl_usr_ses_note" FOREIGN KEY ("client_session") REFERENCES "client_session" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
