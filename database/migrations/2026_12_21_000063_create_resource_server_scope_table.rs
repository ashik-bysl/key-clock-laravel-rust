use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "resource_server_scope" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "name" varchar(255) NOT NULL,
  "icon_uri" varchar(255),
  "resource_server_id" varchar(36) NOT NULL,
  "display_name" varchar(255)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "uk_frsrst700s9v50bu18ws5ha6" ON "resource_server_scope" ("name", "resource_server_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_res_srv_scope_res_srv" ON "resource_server_scope" USING BTREE ("resource_server_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "resource_server_scope" ADD CONSTRAINT "fk_frsrso213xcx4wnkog82ssrfy" FOREIGN KEY ("resource_server_id") REFERENCES "resource_server" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
