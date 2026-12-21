use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "resource_server_resource" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "name" varchar(255) NOT NULL,
  "type" varchar(255),
  "icon_uri" varchar(255),
  "owner" varchar(255) NOT NULL,
  "resource_server_id" varchar(36) NOT NULL,
  "owner_managed_access" boolean NOT NULL DEFAULT false,
  "display_name" varchar(255)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "uk_frsr6t700s9v50bu18ws5ha6" ON "resource_server_resource" ("name", "owner", "resource_server_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_res_srv_res_res_srv" ON "resource_server_resource" USING BTREE ("resource_server_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "resource_server_resource" ADD CONSTRAINT "fk_frsrho213xcx4wnkog82ssrfy" FOREIGN KEY ("resource_server_id") REFERENCES "resource_server" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
