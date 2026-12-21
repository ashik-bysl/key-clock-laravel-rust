use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "required_action_config" (
  "required_action_id" varchar(36) NOT NULL,
  "value" text,
  "name" varchar(255) NOT NULL,
  PRIMARY KEY ("required_action_id", "name")
)"#,
    )
    .statement()
    .await?;

    Ok(())
}
