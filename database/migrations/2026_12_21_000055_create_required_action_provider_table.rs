use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "required_action_provider" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "alias" varchar(255),
  "name" varchar(255),
  "realm_id" varchar(36),
  "enabled" boolean NOT NULL DEFAULT false,
  "default_action" boolean NOT NULL DEFAULT false,
  "provider_id" varchar(255),
  "priority" integer
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_req_act_prov_realm" ON "required_action_provider" USING BTREE ("realm_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "required_action_provider" ADD CONSTRAINT "fk_req_act_realm" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
