use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_federation_config", |table| {
            table.string("user_federation_provider_id").length(36);
            table.string("value").nullable();
            table.string("name");
            table.primary(["user_federation_provider_id", "name"]);
            table.foreign(["user_federation_provider_id"]).references("user_federation_provider", ["id"]).name("fk_t13hpu1j94r2ebpekr39x5eu5").deferrable();
        })
        .await
}
