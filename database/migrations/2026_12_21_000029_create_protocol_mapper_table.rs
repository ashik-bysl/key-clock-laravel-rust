use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("protocol_mapper", |table| {
            table.string("id").length(36).primary();
            table.string("name");
            table.string("protocol");
            table.string("protocol_mapper_name");
            table.string("client_id").length(36).nullable();
            table.string("client_scope_id").length(36).nullable();
            table.index(["client_scope_id"]).name("idx_clscope_protmap");
            table.index(["client_id"]).name("idx_protocol_mapper_client");
            table.foreign(["client_scope_id"]).references("client_scope", ["id"]).name("fk_cli_scope_mapper").deferrable();
            table.foreign(["client_id"]).references("client", ["id"]).name("fk_pcm_realm").deferrable();
        })
        .await
}
