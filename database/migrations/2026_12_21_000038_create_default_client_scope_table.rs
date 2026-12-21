use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("default_client_scope", |table| {
            table.string("realm_id").length(36);
            table.string("scope_id").length(36);
            table.boolean("default_scope").default(false);
            table.primary(["realm_id", "scope_id"]);
            table.index(["realm_id"]).name("idx_defcls_realm");
            table.index(["scope_id"]).name("idx_defcls_scope");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_r_def_cli_scope_realm").deferrable();
        })
        .await
}
