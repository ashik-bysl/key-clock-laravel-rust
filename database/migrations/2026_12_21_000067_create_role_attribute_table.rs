use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "role_attribute" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "role_id" varchar(36) NOT NULL,
  "name" varchar(255) NOT NULL,
  "value" varchar(255)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_role_attribute" ON "role_attribute" USING BTREE ("role_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "role_attribute" ADD CONSTRAINT "fk_role_attribute_id" FOREIGN KEY ("role_id") REFERENCES "keycloak_role" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
