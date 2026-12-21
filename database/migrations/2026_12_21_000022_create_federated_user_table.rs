use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("federated_user", |table| {
            table.string("id").primary();
            table.string("storage_provider_id").nullable();
            table.string("realm_id").length(36);
        })
        .await
}
