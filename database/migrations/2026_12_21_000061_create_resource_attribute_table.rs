use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "resource_attribute" (
  "id" varchar(36) PRIMARY KEY NOT NULL DEFAULT 'sybase-needs-something-here',
  "name" varchar(255) NOT NULL,
  "value" varchar(255),
  "resource_id" varchar(36) NOT NULL
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "resource_attribute" ADD CONSTRAINT "fk_5hrm2vlf9ql5fu022kqepovbr" FOREIGN KEY ("resource_id") REFERENCES "resource_server_resource" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
