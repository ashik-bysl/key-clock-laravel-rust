use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("resource_server", |table| {
            table.string("id").length(36).primary();
            table.boolean("allow_rs_remote_mgmt").default(false);
            table.small_integer("policy_enforce_mode");
            table.small_integer("decision_strategy").default(1);
        })
        .await
}
