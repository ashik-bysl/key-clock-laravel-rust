use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "protocol_mapper_config" (
  "protocol_mapper_id" varchar(36) NOT NULL,
  "value" text,
  "name" varchar(255) NOT NULL,
  PRIMARY KEY ("protocol_mapper_id", "name")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "protocol_mapper_config" ADD CONSTRAINT "fk_pmconfig" FOREIGN KEY ("protocol_mapper_id") REFERENCES "protocol_mapper" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
