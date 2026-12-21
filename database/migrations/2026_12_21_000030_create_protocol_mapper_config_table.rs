use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("protocol_mapper_config", |table| {
            table.string("protocol_mapper_id").length(36);
            table.text("value").nullable();
            table.string("name");
            table.primary(["protocol_mapper_id", "name"]);
            table.foreign(["protocol_mapper_id"]).references("protocol_mapper", ["id"]).name("fk_pmconfig").deferrable();
        })
        .await
}
