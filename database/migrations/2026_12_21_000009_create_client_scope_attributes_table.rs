use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client_scope_attributes" (
  "scope_id" varchar(36) NOT NULL,
  "value" varchar(2048),
  "name" varchar(255) NOT NULL,
  PRIMARY KEY ("scope_id", "name")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_clscope_attrs" ON "client_scope_attributes" USING BTREE ("scope_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "client_scope_attributes" ADD CONSTRAINT "fk_cl_scope_attr_scope" FOREIGN KEY ("scope_id") REFERENCES "client_scope" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
