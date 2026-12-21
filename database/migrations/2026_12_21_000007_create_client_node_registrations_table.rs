use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_node_registrations", |table| {
            table.string("client_id").length(36);
            table.integer("value").nullable();
            table.string("name");
            table.primary(["client_id", "name"]);
            table.foreign(["client_id"]).references("client", ["id"]).name("fk4129723ba992f594").deferrable();
        })
        .await
}
