use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("associated_policy", |table| {
            table.string("policy_id").length(36);
            table.string("associated_policy_id").length(36);
            table.primary(["policy_id", "associated_policy_id"]);
            table.index(["associated_policy_id"]).name("idx_assoc_pol_assoc_pol_id");
            table.foreign(["associated_policy_id"]).references("resource_server_policy", ["id"]).name("fk_frsr5s213xcx4wnkog82ssrfy").deferrable();
            table.foreign(["policy_id"]).references("resource_server_policy", ["id"]).name("fk_frsrpas14xcx4wnkog82ssrfy").deferrable();
        })
        .await
}
