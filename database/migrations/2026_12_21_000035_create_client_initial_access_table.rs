use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_initial_access", |table| {
            table.string("id").length(36).primary();
            table.string("realm_id").length(36);
            table.integer("timestamp").nullable();
            table.integer("expiration").nullable();
            table.integer("count").nullable();
            table.integer("remaining_count").nullable();
            table.index(["realm_id"]).name("idx_client_init_acc_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_client_init_acc_realm").deferrable();
        })
        .await
}
