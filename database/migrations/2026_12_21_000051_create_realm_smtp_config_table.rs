use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "realm_smtp_config" (
  "realm_id" varchar(36) NOT NULL,
  "value" varchar(255),
  "name" varchar(255) NOT NULL,
  PRIMARY KEY ("realm_id", "name")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "realm_smtp_config" ADD CONSTRAINT "fk_70ej8xdxgxd0b9hh6180irr0o" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
