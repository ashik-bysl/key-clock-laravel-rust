use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("realm_smtp_config", |table| {
            table.string("realm_id").length(36);
            table.string("value").nullable();
            table.string("name");
            table.primary(["realm_id", "name"]);
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_70ej8xdxgxd0b9hh6180irr0o").deferrable();
        })
        .await
}
