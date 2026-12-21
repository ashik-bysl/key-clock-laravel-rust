use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "enabled" boolean NOT NULL DEFAULT false,
  "full_scope_allowed" boolean NOT NULL DEFAULT false,
  "client_id" varchar(255),
  "not_before" integer,
  "public_client" boolean NOT NULL DEFAULT false,
  "secret" varchar(255),
  "base_url" varchar(255),
  "bearer_only" boolean NOT NULL DEFAULT false,
  "management_url" varchar(255),
  "surrogate_auth_required" boolean NOT NULL DEFAULT false,
  "realm_id" varchar(36),
  "protocol" varchar(255),
  "node_rereg_timeout" integer DEFAULT 0,
  "frontchannel_logout" boolean NOT NULL DEFAULT false,
  "consent_required" boolean NOT NULL DEFAULT false,
  "name" varchar(255),
  "service_accounts_enabled" boolean NOT NULL DEFAULT false,
  "client_authenticator_type" varchar(255),
  "root_url" varchar(255),
  "description" varchar(255),
  "registration_token" varchar(255),
  "standard_flow_enabled" boolean NOT NULL DEFAULT true,
  "implicit_flow_enabled" boolean NOT NULL DEFAULT false,
  "direct_access_grants_enabled" boolean NOT NULL DEFAULT false,
  "always_display_in_console" boolean NOT NULL DEFAULT false
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "uk_b71cjlbenv945rb6gcon438at" ON "client" ("realm_id", "client_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_client_id" ON "client" USING BTREE ("client_id")"#,
    )
    .statement()
    .await?;

    Ok(())
}
