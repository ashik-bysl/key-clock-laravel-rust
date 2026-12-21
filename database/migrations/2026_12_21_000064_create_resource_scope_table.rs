use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("resource_scope", |table| {
            table.string("resource_id").length(36);
            table.string("scope_id").length(36);
            table.primary(["resource_id", "scope_id"]);
            table.index(["scope_id"]).name("idx_res_scope_scope");
            table.foreign(["resource_id"]).references("resource_server_resource", ["id"]).name("fk_frsrpos13xcx4wnkog82ssrfy").deferrable();
            table.foreign(["scope_id"]).references("resource_server_scope", ["id"]).name("fk_frsrps213xcx4wnkog82ssrfy").deferrable();
        })
        .await
}
