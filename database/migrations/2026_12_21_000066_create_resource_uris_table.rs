use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("resource_uris", |table| {
            table.string("resource_id").length(36);
            table.string("value");
            table.primary(["resource_id", "value"]);
            table.foreign(["resource_id"]).references("resource_server_resource", ["id"]).name("fk_resource_server_uris").deferrable();
        })
        .await
}
