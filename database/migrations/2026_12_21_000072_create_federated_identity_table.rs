use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "federated_identity" (
  "identity_provider" varchar(255) NOT NULL,
  "realm_id" varchar(36),
  "federated_user_id" varchar(255),
  "federated_username" varchar(255),
  "token" text,
  "user_id" varchar(36) NOT NULL,
  PRIMARY KEY ("identity_provider", "user_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fedidentity_feduser" ON "federated_identity" USING BTREE ("federated_user_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_fedidentity_user" ON "federated_identity" USING BTREE ("user_id")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "federated_identity" ADD CONSTRAINT "fk404288b92ef007a6" FOREIGN KEY ("user_id") REFERENCES "user_entity" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
