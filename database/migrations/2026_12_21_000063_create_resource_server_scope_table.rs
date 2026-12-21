use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("resource_server_scope", |table| {
            table.string("id").length(36).primary();
            table.string("name");
            table.string("icon_uri").nullable();
            table.string("resource_server_id").length(36);
            table.string("display_name").nullable();
            table.unique(["name", "resource_server_id"]).name("uk_frsrst700s9v50bu18ws5ha6");
            table.index(["resource_server_id"]).name("idx_res_srv_scope_res_srv");
            table.foreign(["resource_server_id"]).references("resource_server", ["id"]).name("fk_frsrso213xcx4wnkog82ssrfy").deferrable();
        })
        .await
}
