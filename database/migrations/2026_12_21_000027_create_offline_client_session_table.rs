use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "offline_client_session" (
  "user_session_id" varchar(36) NOT NULL,
  "client_id" varchar(255) NOT NULL,
  "offline_flag" varchar(4) NOT NULL,
  "timestamp" integer,
  "data" text,
  "client_storage_provider" varchar(36) NOT NULL DEFAULT 'local',
  "external_client_id" varchar(255) NOT NULL DEFAULT 'local',
  PRIMARY KEY ("user_session_id", "client_id", "client_storage_provider", "external_client_id", "offline_flag")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_offline_css_preload" ON "offline_client_session" USING BTREE ("client_id", "offline_flag")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_us_sess_id_on_cl_sess" ON "offline_client_session" USING BTREE ("user_session_id")"#,
    )
    .statement()
    .await?;

    Ok(())
}
