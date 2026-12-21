use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "authenticator_config_entry" (
  "authenticator_id" varchar(36) NOT NULL,
  "value" text,
  "name" varchar(255) NOT NULL,
  PRIMARY KEY ("authenticator_id", "name")
)"#,
    )
    .statement()
    .await?;

    Ok(())
}
