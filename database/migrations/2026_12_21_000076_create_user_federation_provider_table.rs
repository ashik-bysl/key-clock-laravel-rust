use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "user_federation_provider" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "changed_sync_period" integer,
  "display_name" varchar(255),
  "full_sync_period" integer,
  "last_sync" integer,
  "priority" integer,
  "provider_name" varchar(255),
  "realm_id" varchar(36)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_usr_fed_prv_realm" ON "user_federation_provider" USING BTREE ("realm_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "user_federation_provider" ADD CONSTRAINT "fk_1fj32f6ptolw2qy60cd8n01e8" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
