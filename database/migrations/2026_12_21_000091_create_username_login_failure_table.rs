use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "username_login_failure" (
  "realm_id" varchar(36) NOT NULL,
  "username" varchar(255) NOT NULL,
  "failed_login_not_before" integer,
  "last_failure" bigint,
  "last_ip_failure" varchar(255),
  "num_failures" integer,
  PRIMARY KEY ("realm_id", "username")
)"#,
    )
    .statement()
    .await?;

    Ok(())
}
