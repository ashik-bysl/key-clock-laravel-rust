use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("required_action_config", |table| {
            table.string("required_action_id").length(36);
            table.text("value").nullable();
            table.string("name");
            table.primary(["required_action_id", "name"]);
        })
        .await
}
