use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("resource_server_perm_ticket", |table| {
            table.string("id").length(36).primary();
            table.string("owner");
            table.string("requester");
            table.big_integer("created_timestamp");
            table.big_integer("granted_timestamp").nullable();
            table.string("resource_id").length(36);
            table.string("scope_id").length(36).nullable();
            table.string("resource_server_id").length(36);
            table.string("policy_id").length(36).nullable();
            table.unique(["owner", "requester", "resource_server_id", "resource_id", "scope_id"]).name("uk_frsr6t700s9v50bu18ws5pmt");
            table.foreign(["resource_server_id"]).references("resource_server", ["id"]).name("fk_frsrho213xcx4wnkog82sspmt").deferrable();
            table.foreign(["resource_id"]).references("resource_server_resource", ["id"]).name("fk_frsrho213xcx4wnkog83sspmt").deferrable();
            table.foreign(["scope_id"]).references("resource_server_scope", ["id"]).name("fk_frsrho213xcx4wnkog84sspmt").deferrable();
            table.foreign(["policy_id"]).references("resource_server_policy", ["id"]).name("fk_frsrpo2128cx4wnkog82ssrfy").deferrable();
        })
        .await
}
