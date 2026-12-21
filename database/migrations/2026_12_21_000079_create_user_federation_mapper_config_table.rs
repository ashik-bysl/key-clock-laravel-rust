use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_federation_mapper_config", |table| {
            table.string("user_federation_mapper_id").length(36);
            table.string("value").nullable();
            table.string("name");
            table.primary(["user_federation_mapper_id", "name"]);
            table.foreign(["user_federation_mapper_id"]).references("user_federation_mapper", ["id"]).name("fk_fedmapper_cfg").deferrable();
        })
        .await
}
