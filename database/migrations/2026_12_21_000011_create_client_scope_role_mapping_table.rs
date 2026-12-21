use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client_scope_role_mapping" (
  "scope_id" varchar(36) NOT NULL,
  "role_id" varchar(36) NOT NULL,
  PRIMARY KEY ("scope_id", "role_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_clscope_role" ON "client_scope_role_mapping" USING BTREE ("scope_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_role_clscope" ON "client_scope_role_mapping" USING BTREE ("role_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "client_scope_role_mapping" ADD CONSTRAINT "fk_cl_scope_rm_scope" FOREIGN KEY ("scope_id") REFERENCES "client_scope" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
