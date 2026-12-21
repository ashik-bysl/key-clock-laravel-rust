use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.query(
        r#"CREATE TABLE "keycloak_role" (
  "id" varchar(36) PRIMARY KEY NOT NULL,
  "client_realm_constraint" varchar(255),
  "client_role" boolean NOT NULL DEFAULT false,
  "description" varchar(255),
  "name" varchar(255),
  "realm_id" varchar(255),
  "client" varchar(36),
  "realm" varchar(36)
)"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE UNIQUE INDEX "UK_J3RWUVD56ONTGSUHOGM184WW2-2" ON "keycloak_role" ("name", "client_realm_constraint")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_keycloak_role_client" ON "keycloak_role" USING BTREE ("client")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"CREATE INDEX "idx_keycloak_role_realm" ON "keycloak_role" USING BTREE ("realm")"#,
    )
    .statement()
    .await?;

    tx.query(
        r#"ALTER TABLE "keycloak_role" ADD CONSTRAINT "fk_6vyqfe4cn4wlq8r6kt5vdsj5c" FOREIGN KEY ("realm") REFERENCES "realm" ("id") DEFERRABLE INITIALLY IMMEDIATE"#,
    )
    .statement()
    .await?;

    Ok(())
}
