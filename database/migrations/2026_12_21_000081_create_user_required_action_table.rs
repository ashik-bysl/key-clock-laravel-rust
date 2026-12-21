use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_required_action", |table| {
            table.string("user_id").length(36);
            table.string("required_action").default(" ");
            table.primary(["required_action", "user_id"]);
            table.index(["user_id"]).name("idx_user_reqactions");
            table.foreign(["user_id"]).references("user_entity", ["id"]).name("fk_6qj3w1jw9cvafhe19bwsiuvmd").deferrable();
        })
        .await
}
