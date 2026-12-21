use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("authenticator_config", |table| {
            table.string("id").length(36).primary();
            table.string("alias").nullable();
            table.string("realm_id").length(36).nullable();
            table.index(["realm_id"]).name("idx_auth_config_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_auth_realm").deferrable();
        })
        .await
}
