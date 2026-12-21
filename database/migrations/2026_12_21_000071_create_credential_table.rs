use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "credential" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "salt" bytea,
  "type" varchar(255),
  "user_id" varchar(36),
  "created_date" bigint,
  "user_label" varchar(255),
  "secret_data" text,
  "credential_data" text,
  "priority" integer
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_user_credential" ON "credential" USING BTREE ("user_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "credential" ADD CONSTRAINT "fk_pfyr0glasqyl0dei3kl69r6v0" FOREIGN KEY ("user_id") REFERENCES "user_entity" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
