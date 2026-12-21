use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fed_user_credential", |table| {
            table.string("id").length(36).primary();
            table.binary("salt").nullable();
            table.string("type").nullable();
            table.big_integer("created_date").nullable();
            table.string("user_id");
            table.string("realm_id").length(36);
            table.string("storage_provider_id").length(36).nullable();
            table.string("user_label").nullable();
            table.text("secret_data").nullable();
            table.text("credential_data").nullable();
            table.integer("priority").nullable();
            table.index(["user_id", "type"]).name("idx_fu_credential");
            table.index(["realm_id", "user_id"]).name("idx_fu_credential_ru");
        })
        .await
}
