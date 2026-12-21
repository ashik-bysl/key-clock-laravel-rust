use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("scope_mapping", |table| {
            table.string("client_id").length(36);
            table.string("role_id").length(36);
            table.primary(["client_id", "role_id"]);
            table.index(["role_id"]).name("idx_scope_mapping_role");
            table.foreign(["client_id"]).references("client", ["id"]).name("fk_ouse064plmlr732lxjcn1q5f1").deferrable();
        })
        .await
}
