use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "realm_localizations" (
  "realm_id" varchar(255) NOT NULL,
  "locale" varchar(255) NOT NULL,
  "texts" text NOT NULL,
  PRIMARY KEY ("realm_id", "locale")
)"#,
    )
    .statement()
    .await?;

    Ok(())
}
