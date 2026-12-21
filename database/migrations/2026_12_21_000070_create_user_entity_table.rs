use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "user_entity" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "email" varchar(255),
  "email_constraint" varchar(255),
  "email_verified" boolean NOT NULL DEFAULT false,
  "enabled" boolean NOT NULL DEFAULT false,
  "federation_link" varchar(255),
  "first_name" varchar(255),
  "last_name" varchar(255),
  "realm_id" varchar(255),
  "username" varchar(255),
  "created_timestamp" bigint,
  "service_account_client_link" varchar(255),
  "not_before" integer NOT NULL DEFAULT 0
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "uk_dykn684sl8up1crfei6eckhd7" ON "user_entity" ("realm_id", "email_constraint")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "uk_ru8tt6t700s9v50bu18ws5ha6" ON "user_entity" ("realm_id", "username")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_user_email" ON "user_entity" USING BTREE ("email")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_user_service_account" ON "user_entity" USING BTREE ("realm_id", "service_account_client_link")"#,
    )
    .statement()
    .await?;

    Ok(())
}
