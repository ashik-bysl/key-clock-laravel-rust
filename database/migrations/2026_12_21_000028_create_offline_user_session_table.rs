use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "offline_user_session" (
  "user_session_id" varchar(36) NOT NULL,
  "user_id" varchar(255) NOT NULL,
  "realm_id" varchar(36) NOT NULL,
  "created_on" integer NOT NULL,
  "offline_flag" varchar(4) NOT NULL,
  "data" text,
  "last_session_refresh" integer NOT NULL DEFAULT 0,
  PRIMARY KEY ("user_session_id", "offline_flag")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_offline_uss_by_user" ON "offline_user_session" USING BTREE ("user_id", "realm_id", "offline_flag")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_offline_uss_by_usersess" ON "offline_user_session" USING BTREE ("realm_id", "offline_flag", "user_session_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_offline_uss_createdon" ON "offline_user_session" USING BTREE ("created_on")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_offline_uss_preload" ON "offline_user_session" USING BTREE ("offline_flag", "created_on", "user_session_id")"#,
    )
    .statement()
    .await?;

    Ok(())
}
