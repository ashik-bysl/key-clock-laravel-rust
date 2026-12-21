use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "default_client_scope" (
  "realm_id" varchar(36) NOT NULL,
  "scope_id" varchar(36) NOT NULL,
  "default_scope" boolean NOT NULL DEFAULT false,
  PRIMARY KEY ("realm_id", "scope_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_defcls_realm" ON "default_client_scope" USING BTREE ("realm_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_defcls_scope" ON "default_client_scope" USING BTREE ("scope_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "default_client_scope" ADD CONSTRAINT "fk_r_def_cli_scope_realm" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
