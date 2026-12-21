use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("realm_enabled_event_types", |table| {
            table.string("realm_id").length(36);
            table.string("value");
            table.primary(["realm_id", "value"]);
            table.index(["realm_id"]).name("idx_realm_evt_types_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_h846o4h0w8epx5nwedrf5y69j").deferrable();
        })
        .await
}
