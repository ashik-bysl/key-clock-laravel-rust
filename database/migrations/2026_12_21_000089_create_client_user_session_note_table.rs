use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_user_session_note", |table| {
            table.string("name");
            table.string("value").length(2048).nullable();
            table.string("client_session").length(36);
            table.primary(["client_session", "name"]);
            table.foreign(["client_session"]).references("client_session", ["id"]).name("fk_cl_usr_ses_note").deferrable();
        })
        .await
}
