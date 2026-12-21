use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("component_config", |table| {
            table.string("id").length(36).primary();
            table.string("component_id").length(36);
            table.string("name");
            table.text("value").nullable();
            table.index(["component_id"]).name("idx_compo_config_compo");
            table.foreign(["component_id"]).references("component", ["id"]).name("fk_component_config").deferrable();
        })
        .await
}
