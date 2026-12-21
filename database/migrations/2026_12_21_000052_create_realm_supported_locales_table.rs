use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("realm_supported_locales", |table| {
            table.string("realm_id").length(36);
            table.string("value");
            table.primary(["realm_id", "value"]);
            table.index(["realm_id"]).name("idx_realm_supp_local_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_supported_locales_realm").deferrable();
        })
        .await
}
