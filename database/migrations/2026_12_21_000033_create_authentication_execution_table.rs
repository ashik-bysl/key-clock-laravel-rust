use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("authentication_execution", |table| {
            table.string("id").length(36).primary();
            table.string("alias").nullable();
            table.string("authenticator").length(36).nullable();
            table.string("realm_id").length(36).nullable();
            table.string("flow_id").length(36).nullable();
            table.integer("requirement").nullable();
            table.integer("priority").nullable();
            table.boolean("authenticator_flow").default(false);
            table.string("auth_flow_id").length(36).nullable();
            table.string("auth_config").length(36).nullable();
            table.index(["flow_id"]).name("idx_auth_exec_flow");
            table.index(["realm_id", "flow_id"]).name("idx_auth_exec_realm_flow");
            table.foreign(["flow_id"]).references("authentication_flow", ["id"]).name("fk_auth_exec_flow").deferrable();
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_auth_exec_realm").deferrable();
        })
        .await
}
