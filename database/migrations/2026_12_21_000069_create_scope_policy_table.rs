use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("scope_policy", |table| {
            table.string("scope_id").length(36);
            table.string("policy_id").length(36);
            table.primary(["scope_id", "policy_id"]);
            table.index(["policy_id"]).name("idx_scope_policy_policy");
            table.foreign(["policy_id"]).references("resource_server_policy", ["id"]).name("fk_frsrasp13xcx4wnkog82ssrfy").deferrable();
            table.foreign(["scope_id"]).references("resource_server_scope", ["id"]).name("fk_frsrpass3xcx4wnkog82ssrfy").deferrable();
        })
        .await
}
