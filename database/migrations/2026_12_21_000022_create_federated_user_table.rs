use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "federated_user" (
  "id" varchar(255) PRIMARY KEY NOT NULL,
  "storage_provider_id" varchar(255),
  "realm_id" varchar(36) NOT NULL
)"#,
    )
    .statement()
    .await?;

    Ok(())
}
