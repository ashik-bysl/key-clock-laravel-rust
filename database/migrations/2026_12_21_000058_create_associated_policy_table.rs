use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "associated_policy" (
  "policy_id" varchar(36) NOT NULL,
  "associated_policy_id" varchar(36) NOT NULL,
  PRIMARY KEY ("policy_id", "associated_policy_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_assoc_pol_assoc_pol_id" ON "associated_policy" USING BTREE ("associated_policy_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "associated_policy" ADD CONSTRAINT "fk_frsr5s213xcx4wnkog82ssrfy" FOREIGN KEY ("associated_policy_id") REFERENCES "resource_server_policy" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "associated_policy" ADD CONSTRAINT "fk_frsrpas14xcx4wnkog82ssrfy" FOREIGN KEY ("policy_id") REFERENCES "resource_server_policy" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
