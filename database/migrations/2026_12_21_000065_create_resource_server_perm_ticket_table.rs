use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "resource_server_perm_ticket" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "owner" varchar(255) NOT NULL,
  "requester" varchar(255) NOT NULL,
  "created_timestamp" bigint NOT NULL,
  "granted_timestamp" bigint,
  "resource_id" varchar(36) NOT NULL,
  "scope_id" varchar(36),
  "resource_server_id" varchar(36) NOT NULL,
  "policy_id" varchar(36)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "uk_frsr6t700s9v50bu18ws5pmt" ON "resource_server_perm_ticket" ("owner", "requester", "resource_server_id", "resource_id", "scope_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "resource_server_perm_ticket" ADD CONSTRAINT "fk_frsrho213xcx4wnkog82sspmt" FOREIGN KEY ("resource_server_id") REFERENCES "resource_server" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "resource_server_perm_ticket" ADD CONSTRAINT "fk_frsrho213xcx4wnkog83sspmt" FOREIGN KEY ("resource_id") REFERENCES "resource_server_resource" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "resource_server_perm_ticket" ADD CONSTRAINT "fk_frsrho213xcx4wnkog84sspmt" FOREIGN KEY ("scope_id") REFERENCES "resource_server_scope" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "resource_server_perm_ticket" ADD CONSTRAINT "fk_frsrpo2128cx4wnkog82ssrfy" FOREIGN KEY ("policy_id") REFERENCES "resource_server_policy" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
