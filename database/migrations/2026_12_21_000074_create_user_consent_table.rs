use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "user_consent" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "client_id" varchar(255),
  "user_id" varchar(36) NOT NULL,
  "created_date" bigint,
  "last_updated_date" bigint,
  "client_storage_provider" varchar(36),
  "external_client_id" varchar(255)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "uk_jkuwuvd56ontgsuhogm8uewrt" ON "user_consent" ("client_id", "client_storage_provider", "external_client_id", "user_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_user_consent" ON "user_consent" USING BTREE ("user_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "user_consent" ADD CONSTRAINT "fk_grntcsnt_user" FOREIGN KEY ("user_id") REFERENCES "user_entity" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
