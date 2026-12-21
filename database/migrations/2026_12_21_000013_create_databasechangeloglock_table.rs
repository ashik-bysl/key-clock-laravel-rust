use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "databasechangeloglock" (
  "id" integer PRIMARY KEY NOT NULL,
  "locked" boolean NOT NULL,
  "lockgranted" timestamp,
  "lockedby" varchar(255)
)"#,
    )
    .statement()
    .await?;

    Ok(())
}
