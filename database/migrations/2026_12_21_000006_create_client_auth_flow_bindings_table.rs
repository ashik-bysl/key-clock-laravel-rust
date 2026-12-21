use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_auth_flow_bindings", |table| {
            table.string("client_id").length(36);
            table.string("flow_id").length(36).nullable();
            table.string("binding_name");
            table.primary(["client_id", "binding_name"]);
        })
        .await
}
