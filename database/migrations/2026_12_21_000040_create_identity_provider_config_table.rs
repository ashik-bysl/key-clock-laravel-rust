use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("identity_provider_config", |table| {
            table.string("identity_provider_id").length(36);
            table.text("value").nullable();
            table.string("name");
            table.primary(["identity_provider_id", "name"]);
            table.foreign(["identity_provider_id"]).references("identity_provider", ["internal_id"]).name("fkdc4897cf864c4e43").deferrable();
        })
        .await
}
