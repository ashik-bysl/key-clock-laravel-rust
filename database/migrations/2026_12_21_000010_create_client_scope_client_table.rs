use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_scope_client", |table| {
            table.string("client_id");
            table.string("scope_id");
            table.boolean("default_scope").default(false);
            table.primary(["client_id", "scope_id"]);
            table.index(["scope_id"]).name("idx_cl_clscope");
            table.index(["client_id"]).name("idx_clscope_cl");
        })
        .await
}
