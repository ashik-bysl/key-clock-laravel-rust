use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("resource_server_policy", |table| {
            table.string("id").length(36).primary();
            table.string("name");
            table.string("description").nullable();
            table.string("type");
            table.small_integer("decision_strategy").nullable();
            table.small_integer("logic").nullable();
            table.string("resource_server_id").length(36);
            table.string("owner").nullable();
            table.unique(["name", "resource_server_id"]).name("uk_frsrpt700s9v50bu18ws5ha6");
            table.index(["resource_server_id"]).name("idx_res_serv_pol_res_serv");
            table.foreign(["resource_server_id"]).references("resource_server", ["id"]).name("fk_frsrpo213xcx4wnkog82ssrfy").deferrable();
        })
        .await
}
