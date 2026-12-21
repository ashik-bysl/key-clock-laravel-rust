use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "group_role_mapping" (
  "role_id" varchar(36) NOT NULL,
  "group_id" varchar(36) NOT NULL,
  PRIMARY KEY ("role_id", "group_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_group_role_mapp_group" ON "group_role_mapping" USING BTREE ("group_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "group_role_mapping" ADD CONSTRAINT "fk_group_role_group" FOREIGN KEY ("group_id") REFERENCES "keycloak_group" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
