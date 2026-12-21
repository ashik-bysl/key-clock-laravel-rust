use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("user_session", |table| {
            table.string("id").length(36).primary();
            table.string("auth_method").nullable();
            table.string("ip_address").nullable();
            table.integer("last_session_refresh").nullable();
            table.string("login_username").nullable();
            table.string("realm_id").nullable();
            table.boolean("remember_me").default(false);
            table.integer("started").nullable();
            table.string("user_id").nullable();
            table.integer("user_session_state").nullable();
            table.string("broker_session_id").nullable();
            table.string("broker_user_id").nullable();
        })
        .await
}
