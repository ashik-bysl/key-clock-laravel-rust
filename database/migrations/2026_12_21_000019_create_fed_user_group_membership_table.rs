use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fed_user_group_membership", |table| {
            table.string("group_id").length(36);
            table.string("user_id");
            table.string("realm_id").length(36);
            table.string("storage_provider_id").length(36).nullable();
            table.primary(["group_id", "user_id"]);
            table.index(["user_id", "group_id"]).name("idx_fu_group_membership");
            table.index(["realm_id", "user_id"]).name("idx_fu_group_membership_ru");
        })
        .await
}
