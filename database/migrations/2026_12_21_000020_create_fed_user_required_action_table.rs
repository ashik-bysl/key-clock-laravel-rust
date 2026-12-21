use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("fed_user_required_action", |table| {
            table.string("required_action").default(" ");
            table.string("user_id");
            table.string("realm_id").length(36);
            table.string("storage_provider_id").length(36).nullable();
            table.primary(["required_action", "user_id"]);
            table.index(["user_id", "required_action"]).name("idx_fu_required_action");
            table.index(["realm_id", "user_id"]).name("idx_fu_required_action_ru");
        })
        .await
}
