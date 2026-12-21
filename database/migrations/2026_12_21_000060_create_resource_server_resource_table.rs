use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("resource_server_resource", |table| {
            table.string("id").length(36).primary();
            table.string("name");
            table.string("type").nullable();
            table.string("icon_uri").nullable();
            table.string("owner");
            table.string("resource_server_id").length(36);
            table.boolean("owner_managed_access").default(false);
            table.string("display_name").nullable();
            table.unique(["name", "owner", "resource_server_id"]).name("uk_frsr6t700s9v50bu18ws5ha6");
            table.index(["resource_server_id"]).name("idx_res_srv_res_res_srv");
            table.foreign(["resource_server_id"]).references("resource_server", ["id"]).name("fk_frsrho213xcx4wnkog82ssrfy").deferrable();
        })
        .await
}
