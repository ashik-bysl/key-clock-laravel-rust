use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_session_auth_status", |table| {
            table.string("authenticator").length(36);
            table.integer("status").nullable();
            table.string("client_session").length(36);
            table.primary(["client_session", "authenticator"]);
            table.foreign(["client_session"]).references("client_session", ["id"]).name("auth_status_constraint").deferrable();
        })
        .await
}
