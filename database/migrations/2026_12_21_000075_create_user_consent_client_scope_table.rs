use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "user_consent_client_scope" (
  "user_consent_id" varchar(36) NOT NULL,
  "scope_id" varchar(36) NOT NULL,
  PRIMARY KEY ("user_consent_id", "scope_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_usconsent_clscope" ON "user_consent_client_scope" USING BTREE ("user_consent_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "user_consent_client_scope" ADD CONSTRAINT "fk_grntcsnt_clsc_usc" FOREIGN KEY ("user_consent_id") REFERENCES "user_consent" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
