use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "composite_role" (
  "composite" varchar(36) NOT NULL,
  "child_role" varchar(36) NOT NULL,
  PRIMARY KEY ("composite", "child_role")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_composite" ON "composite_role" USING BTREE ("composite")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_composite_child" ON "composite_role" USING BTREE ("child_role")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "composite_role" ADD CONSTRAINT "fk_a63wvekftu8jo1pnj81e7mce2" FOREIGN KEY ("composite") REFERENCES "keycloak_role" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "composite_role" ADD CONSTRAINT "fk_gr7thllb9lu8q4vqa4524jjy8" FOREIGN KEY ("child_role") REFERENCES "keycloak_role" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
