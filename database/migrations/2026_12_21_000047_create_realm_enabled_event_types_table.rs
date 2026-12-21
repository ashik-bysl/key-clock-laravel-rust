use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "realm_enabled_event_types" (
  "realm_id" varchar(36) NOT NULL,
  "value" varchar(255) NOT NULL,
  PRIMARY KEY ("realm_id", "value")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_realm_evt_types_realm" ON "realm_enabled_event_types" USING BTREE ("realm_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "realm_enabled_event_types" ADD CONSTRAINT "fk_h846o4h0w8epx5nwedrf5y69j" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
