use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("authentication_flow", |table| {
            table.string("id").length(36).primary();
            table.string("alias").nullable();
            table.string("description").nullable();
            table.string("realm_id").length(36).nullable();
            table.string("provider_id").length(36).default("basic-flow");
            table.boolean("top_level").default(false);
            table.boolean("built_in").default(false);
            table.index(["realm_id"]).name("idx_auth_flow_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_auth_flow_realm").deferrable();
        })
        .await
}
