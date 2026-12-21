use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "identity_provider" (
  "internal_id" varchar(36) PRIMARY KEY NOT NULL,
  "enabled" boolean NOT NULL DEFAULT false,
  "provider_alias" varchar(255),
  "provider_id" varchar(255),
  "store_token" boolean NOT NULL DEFAULT false,
  "authenticate_by_default" boolean NOT NULL DEFAULT false,
  "realm_id" varchar(36),
  "add_token_role" boolean NOT NULL DEFAULT true,
  "trust_email" boolean NOT NULL DEFAULT false,
  "first_broker_login_flow_id" varchar(36),
  "post_broker_login_flow_id" varchar(36),
  "provider_display_name" varchar(255),
  "link_only" boolean NOT NULL DEFAULT false
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "uk_2daelwnibji49avxsrtuf6xj33" ON "identity_provider" ("provider_alias", "realm_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_ident_prov_realm" ON "identity_provider" USING BTREE ("realm_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "identity_provider" ADD CONSTRAINT "fk2b4ebc52ae5c3b34" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
