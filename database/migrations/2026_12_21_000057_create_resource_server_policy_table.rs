use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "resource_server_policy" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "name" varchar(255) NOT NULL,
  "description" varchar(255),
  "type" varchar(255) NOT NULL,
  "decision_strategy" smallint,
  "logic" smallint,
  "resource_server_id" varchar(36) NOT NULL,
  "owner" varchar(255)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "uk_frsrpt700s9v50bu18ws5ha6" ON "resource_server_policy" ("name", "resource_server_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_res_serv_pol_res_serv" ON "resource_server_policy" USING BTREE ("resource_server_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "resource_server_policy" ADD CONSTRAINT "fk_frsrpo213xcx4wnkog82ssrfy" FOREIGN KEY ("resource_server_id") REFERENCES "resource_server" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
