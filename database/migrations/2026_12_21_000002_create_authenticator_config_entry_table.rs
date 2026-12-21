use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("authenticator_config_entry", |table| {
            table.string("authenticator_id").length(36);
            table.text("value").nullable();
            table.string("name");
            table.primary(["authenticator_id", "name"]);
        })
        .await
}
