use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "component_config" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "component_id" varchar(36) NOT NULL,
  "name" varchar(255) NOT NULL,
  "value" text
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_compo_config_compo" ON "component_config" USING BTREE ("component_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "component_config" ADD CONSTRAINT "fk_component_config" FOREIGN KEY ("component_id") REFERENCES "component" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
