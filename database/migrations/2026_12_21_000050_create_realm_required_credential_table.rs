use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "realm_required_credential" (
  "type" varchar(255) NOT NULL,
  "form_label" varchar(255),
  "input" boolean NOT NULL DEFAULT false,
  "secret" boolean NOT NULL DEFAULT false,
  "realm_id" varchar(36) NOT NULL,
  PRIMARY KEY ("realm_id", "type")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "realm_required_credential" ADD CONSTRAINT "fk_5hg65lybevavkqfki3kponh9v" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
