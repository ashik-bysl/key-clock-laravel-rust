use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_attributes", |table| {
            table.string("client_id").length(36);
            table.string("name");
            table.text("value").nullable();
            table.primary(["client_id", "name"]);
            table.foreign(["client_id"]).references("client", ["id"]).name("fk3c47c64beacca966").deferrable();
        })
        .await
}
