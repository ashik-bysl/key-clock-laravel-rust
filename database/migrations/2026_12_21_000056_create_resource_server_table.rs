use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "resource_server" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "allow_rs_remote_mgmt" boolean NOT NULL DEFAULT false,
  "policy_enforce_mode" smallint NOT NULL,
  "decision_strategy" smallint NOT NULL DEFAULT 1
)"#,
    )
    .statement()
    .await?;

    Ok(())
}
