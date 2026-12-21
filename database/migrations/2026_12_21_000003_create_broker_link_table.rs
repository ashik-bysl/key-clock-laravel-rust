use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("broker_link", |table| {
            table.string("identity_provider");
            table.string("storage_provider_id").nullable();
            table.string("realm_id").length(36);
            table.string("broker_user_id").nullable();
            table.string("broker_username").nullable();
            table.text("token").nullable();
            table.string("user_id");
            table.primary(["identity_provider", "user_id"]);
        })
        .await
}
