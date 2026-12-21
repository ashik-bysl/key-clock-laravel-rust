use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "fed_user_consent_cl_scope" (
  "user_consent_id" varchar(36) NOT NULL,
  "scope_id" varchar(36) NOT NULL,
  PRIMARY KEY ("user_consent_id", "scope_id")
)"#,
    )
    .statement()
    .await?;

    Ok(())
}
