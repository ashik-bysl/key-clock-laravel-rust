use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_session", |table| {
            table.string("id").length(36).primary();
            table.string("client_id").length(36).nullable();
            table.string("redirect_uri").nullable();
            table.string("state").nullable();
            table.integer("timestamp").nullable();
            table.string("session_id").length(36).nullable();
            table.string("auth_method").nullable();
            table.string("realm_id").nullable();
            table.string("auth_user_id").length(36).nullable();
            table.string("current_action").length(36).nullable();
            table.index(["session_id"]).name("idx_client_session_session");
            table.foreign(["session_id"]).references("user_session", ["id"]).name("fk_b4ao2vcvat6ukau74wbwtfqo1").deferrable();
        })
        .await
}
