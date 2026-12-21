use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "component" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "name" varchar(255),
  "parent_id" varchar(36),
  "provider_id" varchar(36),
  "provider_type" varchar(255),
  "realm_id" varchar(36),
  "sub_type" varchar(255)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_component_provider_type" ON "component" USING BTREE ("provider_type")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_component_realm" ON "component" USING BTREE ("realm_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "component" ADD CONSTRAINT "fk_component_realm" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
