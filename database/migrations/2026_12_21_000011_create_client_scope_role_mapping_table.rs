use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_scope_role_mapping", |table| {
            table.string("scope_id").length(36);
            table.string("role_id").length(36);
            table.primary(["scope_id", "role_id"]);
            table.index(["scope_id"]).name("idx_clscope_role");
            table.index(["role_id"]).name("idx_role_clscope");
            table.foreign(["scope_id"]).references("client_scope", ["id"]).name("fk_cl_scope_rm_scope").deferrable();
        })
        .await
}
