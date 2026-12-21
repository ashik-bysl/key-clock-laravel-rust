use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_group_membership", |table| {
            table.string("group_id").length(36);
            table.string("user_id").length(36);
            table.primary(["group_id", "user_id"]);
            table.index(["user_id"]).name("idx_user_group_mapping");
            table.foreign(["user_id"]).references("user_entity", ["id"]).name("fk_user_group_user").deferrable();
        })
        .await
}
