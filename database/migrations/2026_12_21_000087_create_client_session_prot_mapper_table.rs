use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "client_session_prot_mapper" (
  "protocol_mapper_id" varchar(36) NOT NULL,
  "client_session" varchar(36) NOT NULL,
  PRIMARY KEY ("client_session", "protocol_mapper_id")
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "client_session_prot_mapper" ADD CONSTRAINT "fk_33a8sgqw18i532811v7o2dk89" FOREIGN KEY ("client_session") REFERENCES "client_session" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
