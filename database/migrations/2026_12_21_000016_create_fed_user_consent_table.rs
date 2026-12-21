use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fed_user_consent", |table| {
            table.string("id").length(36).primary();
            table.string("client_id").nullable();
            table.string("user_id");
            table.string("realm_id").length(36);
            table.string("storage_provider_id").length(36).nullable();
            table.big_integer("created_date").nullable();
            table.big_integer("last_updated_date").nullable();
            table.string("client_storage_provider").length(36).nullable();
            table.string("external_client_id").nullable();
            table.index(["user_id", "client_storage_provider", "external_client_id"]).name("idx_fu_cnsnt_ext");
            table.index(["user_id", "client_id"]).name("idx_fu_consent");
            table.index(["realm_id", "user_id"]).name("idx_fu_consent_ru");
        })
        .await
}
