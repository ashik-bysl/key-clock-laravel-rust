use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("resource_policy", |table| {
            table.string("resource_id").length(36);
            table.string("policy_id").length(36);
            table.primary(["resource_id", "policy_id"]);
            table.index(["policy_id"]).name("idx_res_policy_policy");
            table.foreign(["resource_id"]).references("resource_server_resource", ["id"]).name("fk_frsrpos53xcx4wnkog82ssrfy").deferrable();
            table.foreign(["policy_id"]).references("resource_server_policy", ["id"]).name("fk_frsrpp213xcx4wnkog82ssrfy").deferrable();
        })
        .await
}
