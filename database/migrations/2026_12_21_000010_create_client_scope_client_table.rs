use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client_scope_client" (
  "client_id" varchar(255) NOT NULL,
  "scope_id" varchar(255) NOT NULL,
  "default_scope" boolean NOT NULL DEFAULT false,
  PRIMARY KEY ("client_id", "scope_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_cl_clscope" ON "client_scope_client" USING BTREE ("scope_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_clscope_cl" ON "client_scope_client" USING BTREE ("client_id")"#,
    )
    .statement()
    .await?;

    Ok(())
}
