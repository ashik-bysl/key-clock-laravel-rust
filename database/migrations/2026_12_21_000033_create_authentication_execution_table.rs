use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "authentication_execution" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "alias" varchar(255),
  "authenticator" varchar(36),
  "realm_id" varchar(36),
  "flow_id" varchar(36),
  "requirement" integer,
  "priority" integer,
  "authenticator_flow" boolean NOT NULL DEFAULT false,
  "auth_flow_id" varchar(36),
  "auth_config" varchar(36)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_auth_exec_flow" ON "authentication_execution" USING BTREE ("flow_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_auth_exec_realm_flow" ON "authentication_execution" USING BTREE ("realm_id", "flow_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "authentication_execution" ADD CONSTRAINT "fk_auth_exec_flow" FOREIGN KEY ("flow_id") REFERENCES "authentication_flow" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "authentication_execution" ADD CONSTRAINT "fk_auth_exec_realm" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
