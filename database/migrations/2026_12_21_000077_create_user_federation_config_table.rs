use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "user_federation_config" (
  "user_federation_provider_id" varchar(36) NOT NULL,
  "value" varchar(255),
  "name" varchar(255) NOT NULL,
  PRIMARY KEY ("user_federation_provider_id", "name")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "user_federation_config" ADD CONSTRAINT "fk_t13hpu1j94r2ebpekr39x5eu5" FOREIGN KEY ("user_federation_provider_id") REFERENCES "user_federation_provider" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
