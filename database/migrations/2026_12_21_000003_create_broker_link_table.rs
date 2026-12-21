use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "broker_link" (
  "identity_provider" varchar(255) NOT NULL,
  "storage_provider_id" varchar(255),
  "realm_id" varchar(36) NOT NULL,
  "broker_user_id" varchar(255),
  "broker_username" varchar(255),
  "token" text,
  "user_id" varchar(255) NOT NULL,
  PRIMARY KEY ("identity_provider", "user_id")
)"#,
    )
    .statement()
    .await?;

    Ok(())
}
