use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("role_attribute", |table| {
            table.string("id").length(36).primary();
            table.string("role_id").length(36);
            table.string("name");
            table.string("value").nullable();
            table.index(["role_id"]).name("idx_role_attribute");
            table.foreign(["role_id"]).references("keycloak_role", ["id"]).name("fk_role_attribute_id").deferrable();
        })
        .await
}
