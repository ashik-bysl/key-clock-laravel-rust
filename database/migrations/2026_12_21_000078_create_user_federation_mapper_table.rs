use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "user_federation_mapper" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "name" varchar(255) NOT NULL,
  "federation_provider_id" varchar(36) NOT NULL,
  "federation_mapper_type" varchar(255) NOT NULL,
  "realm_id" varchar(36) NOT NULL
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_usr_fed_map_fed_prv" ON "user_federation_mapper" USING BTREE ("federation_provider_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_usr_fed_map_realm" ON "user_federation_mapper" USING BTREE ("realm_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "user_federation_mapper" ADD CONSTRAINT "fk_fedmapperpm_fedprv" FOREIGN KEY ("federation_provider_id") REFERENCES "user_federation_provider" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "user_federation_mapper" ADD CONSTRAINT "fk_fedmapperpm_realm" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
