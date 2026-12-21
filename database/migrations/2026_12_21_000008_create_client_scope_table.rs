use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_scope", |table| {
            table.string("id").length(36).primary();
            table.string("name").nullable();
            table.string("realm_id").length(36).nullable();
            table.string("description").nullable();
            table.string("protocol").nullable();
            table.unique(["realm_id", "name"]).name("uk_cli_scope");
            table.index(["realm_id"]).name("idx_realm_clscope");
        })
        .await
}
