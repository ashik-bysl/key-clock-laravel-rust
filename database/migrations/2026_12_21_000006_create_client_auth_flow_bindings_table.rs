use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client_auth_flow_bindings" (
  "client_id" varchar(36) NOT NULL,
  "flow_id" varchar(36),
  "binding_name" varchar(255) NOT NULL,
  PRIMARY KEY ("client_id", "binding_name")
)"#,
    )
    .statement()
    .await?;

    Ok(())
}
