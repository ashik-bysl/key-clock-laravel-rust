use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_scope_attributes", |table| {
            table.string("scope_id").length(36);
            table.string("value").length(2048).nullable();
            table.string("name");
            table.primary(["scope_id", "name"]);
            table.index(["scope_id"]).name("idx_clscope_attrs");
            table.foreign(["scope_id"]).references("client_scope", ["id"]).name("fk_cl_scope_attr_scope").deferrable();
        })
        .await
}
