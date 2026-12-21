use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "authentication_flow" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "alias" varchar(255),
  "description" varchar(255),
  "realm_id" varchar(36),
  "provider_id" varchar(36) NOT NULL DEFAULT 'basic-flow',
  "top_level" boolean NOT NULL DEFAULT false,
  "built_in" boolean NOT NULL DEFAULT false
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_auth_flow_realm" ON "authentication_flow" USING BTREE ("realm_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "authentication_flow" ADD CONSTRAINT "fk_auth_flow_realm" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
