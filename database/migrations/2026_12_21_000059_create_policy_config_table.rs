use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("policy_config", |table| {
            table.string("policy_id").length(36);
            table.string("name");
            table.text("value").nullable();
            table.primary(["policy_id", "name"]);
            table.foreign(["policy_id"]).references("resource_server_policy", ["id"]).name("fkdc34197cf864c4e43").deferrable();
        })
        .await
}
