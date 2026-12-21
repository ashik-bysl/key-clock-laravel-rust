use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "keycloak_group" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "name" varchar(255),
  "parent_group" varchar(36) NOT NULL,
  "realm_id" varchar(36)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "sibling_names" ON "keycloak_group" ("realm_id", "parent_group", "name")"#,
    )
    .statement()
    .await?;

    Ok(())
}
