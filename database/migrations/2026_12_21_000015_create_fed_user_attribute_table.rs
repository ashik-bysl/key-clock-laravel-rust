use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fed_user_attribute", |table| {
            table.string("id").length(36).primary();
            table.string("name");
            table.string("user_id");
            table.string("realm_id").length(36);
            table.string("storage_provider_id").length(36).nullable();
            table.string("value").length(2024).nullable();
            table.index(["user_id", "realm_id", "name"]).name("idx_fu_attribute");
        })
        .await
}
