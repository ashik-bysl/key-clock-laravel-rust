use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fed_user_role_mapping", |table| {
            table.string("role_id").length(36);
            table.string("user_id");
            table.string("realm_id").length(36);
            table.string("storage_provider_id").length(36).nullable();
            table.primary(["role_id", "user_id"]);
            table.index(["user_id", "role_id"]).name("idx_fu_role_mapping");
            table.index(["realm_id", "user_id"]).name("idx_fu_role_mapping_ru");
        })
        .await
}
