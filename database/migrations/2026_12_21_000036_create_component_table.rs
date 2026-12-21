use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("component", |table| {
            table.string("id").length(36).primary();
            table.string("name").nullable();
            table.string("parent_id").length(36).nullable();
            table.string("provider_id").length(36).nullable();
            table.string("provider_type").nullable();
            table.string("realm_id").length(36).nullable();
            table.string("sub_type").nullable();
            table.index(["provider_type"]).name("idx_component_provider_type");
            table.index(["realm_id"]).name("idx_component_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_component_realm").deferrable();
        })
        .await
}
