use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "redirect_uris" (
  "client_id" varchar(36) NOT NULL,
  "value" varchar(255) NOT NULL,
  PRIMARY KEY ("client_id", "value")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_redir_uri_client" ON "redirect_uris" USING BTREE ("client_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "redirect_uris" ADD CONSTRAINT "fk_1burs8pb4ouj97h5wuppahv9f" FOREIGN KEY ("client_id") REFERENCES "client" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
