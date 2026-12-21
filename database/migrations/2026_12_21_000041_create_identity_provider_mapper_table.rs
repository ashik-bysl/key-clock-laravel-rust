use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "identity_provider_mapper" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "name" varchar(255) NOT NULL,
  "idp_alias" varchar(255) NOT NULL,
  "idp_mapper_name" varchar(255) NOT NULL,
  "realm_id" varchar(36) NOT NULL
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_id_prov_mapp_realm" ON "identity_provider_mapper" USING BTREE ("realm_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "identity_provider_mapper" ADD CONSTRAINT "fk_idpm_realm" FOREIGN KEY ("realm_id") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
