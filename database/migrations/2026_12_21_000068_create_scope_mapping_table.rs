use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "scope_mapping" (
  "client_id" varchar(36) NOT NULL,
  "role_id" varchar(36) NOT NULL,
  PRIMARY KEY ("client_id", "role_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_scope_mapping_role" ON "scope_mapping" USING BTREE ("role_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "scope_mapping" ADD CONSTRAINT "fk_ouse064plmlr732lxjcn1q5f1" FOREIGN KEY ("client_id") REFERENCES "client" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
