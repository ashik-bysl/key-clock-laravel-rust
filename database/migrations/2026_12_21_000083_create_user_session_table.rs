use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "user_session" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "auth_method" varchar(255),
  "ip_address" varchar(255),
  "last_session_refresh" integer,
  "login_username" varchar(255),
  "realm_id" varchar(255),
  "remember_me" boolean NOT NULL DEFAULT false,
  "started" integer,
  "user_id" varchar(255),
  "user_session_state" integer,
  "broker_session_id" varchar(255),
  "broker_user_id" varchar(255)
)"#,
    )
    .statement()
    .await?;

    Ok(())
}
