use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_session_note", |table| {
            table.string("name");
            table.string("value").nullable();
            table.string("client_session").length(36);
            table.primary(["client_session", "name"]);
            table.foreign(["client_session"]).references("client_session", ["id"]).name("fk5edfb00ff51c2736").deferrable();
        })
        .await
}
