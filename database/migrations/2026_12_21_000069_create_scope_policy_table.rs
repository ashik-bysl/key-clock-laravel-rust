use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "scope_policy" (
  "scope_id" varchar(36) NOT NULL,
  "policy_id" varchar(36) NOT NULL,
  PRIMARY KEY ("scope_id", "policy_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_scope_policy_policy" ON "scope_policy" USING BTREE ("policy_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "scope_policy" ADD CONSTRAINT "fk_frsrasp13xcx4wnkog82ssrfy" FOREIGN KEY ("policy_id") REFERENCES "resource_server_policy" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "scope_policy" ADD CONSTRAINT "fk_frsrpass3xcx4wnkog82ssrfy" FOREIGN KEY ("scope_id") REFERENCES "resource_server_scope" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
