use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("keycloak_role", |table| {
            table.string("id").length(36).primary();
            table.string("client_realm_constraint").nullable();
            table.boolean("client_role").default(false);
            table.string("description").nullable();
            table.string("name").nullable();
            table.string("realm_id").nullable();
            table.string("client").length(36).nullable();
            table.string("realm").length(36).nullable();
            table.unique(["name", "client_realm_constraint"]).name("UK_J3RWUVD56ONTGSUHOGM184WW2-2");
            table.index(["client"]).name("idx_keycloak_role_client");
            table.index(["realm"]).name("idx_keycloak_role_realm");
            table.foreign(["realm"]).references("realm", ["id"]).name("fk_6vyqfe4cn4wlq8r6kt5vdsj5c").deferrable();
        })
        .await
}
