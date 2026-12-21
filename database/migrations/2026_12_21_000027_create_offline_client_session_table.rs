use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("offline_client_session", |table| {
            table.string("user_session_id").length(36);
            table.string("client_id");
            table.string("offline_flag").length(4);
            table.integer("timestamp").nullable();
            table.text("data").nullable();
            table.string("client_storage_provider").length(36).default("local");
            table.string("external_client_id").default("local");
            table.primary(["user_session_id", "client_id", "client_storage_provider", "external_client_id", "offline_flag"]);
            table.index(["client_id", "offline_flag"]).name("idx_offline_css_preload");
            table.index(["user_session_id"]).name("idx_us_sess_id_on_cl_sess");
        })
        .await
}
