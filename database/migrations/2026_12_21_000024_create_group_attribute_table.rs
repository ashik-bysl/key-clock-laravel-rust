use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "group_attribute" (
  "id" varchar(36) PRIMARY KEY NOT NULL DEFAULT 'sybase-needs-something-here',
  "name" varchar(255) NOT NULL,
  "value" varchar(255),
  "group_id" varchar(36) NOT NULL
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_group_att_by_name_value" ON "group_attribute" USING BTREE ("name", (((value)::varchar(250))))"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_group_attr_group" ON "group_attribute" USING BTREE ("group_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "group_attribute" ADD CONSTRAINT "fk_group_attribute_group" FOREIGN KEY ("group_id") REFERENCES "keycloak_group" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
