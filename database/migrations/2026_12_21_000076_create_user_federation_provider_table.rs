use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_federation_provider", |table| {
            table.string("id").length(36).primary();
            table.integer("changed_sync_period").nullable();
            table.string("display_name").nullable();
            table.integer("full_sync_period").nullable();
            table.integer("last_sync").nullable();
            table.integer("priority").nullable();
            table.string("provider_name").nullable();
            table.string("realm_id").length(36).nullable();
            table.index(["realm_id"]).name("idx_usr_fed_prv_realm");
            table.foreign(["realm_id"]).references("realm", ["id"]).name("fk_1fj32f6ptolw2qy60cd8n01e8").deferrable();
        })
        .await
}
