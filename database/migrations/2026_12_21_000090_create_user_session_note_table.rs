use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_session_note", |table| {
            table.string("user_session").length(36);
            table.string("name");
            table.string("value").length(2048).nullable();
            table.primary(["user_session", "name"]);
            table.foreign(["user_session"]).references("user_session", ["id"]).name("fk5edfb00ff51d3472").deferrable();
        })
        .await
}
