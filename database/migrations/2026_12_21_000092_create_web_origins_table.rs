use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "web_origins" (
  "client_id" varchar(36) NOT NULL,
  "value" varchar(255) NOT NULL,
  PRIMARY KEY ("client_id", "value")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_web_orig_client" ON "web_origins" USING BTREE ("client_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "web_origins" ADD CONSTRAINT "fk_lojpho213xcx4wnkog82ssrfy" FOREIGN KEY ("client_id") REFERENCES "client" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
