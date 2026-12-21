use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("offline_user_session", |table| {
            table.string("user_session_id").length(36);
            table.string("user_id");
            table.string("realm_id").length(36);
            table.integer("created_on");
            table.string("offline_flag").length(4);
            table.text("data").nullable();
            table.integer("last_session_refresh").default(0);
            table.primary(["user_session_id", "offline_flag"]);
            table.index(["user_id", "realm_id", "offline_flag"]).name("idx_offline_uss_by_user");
            table.index(["realm_id", "offline_flag", "user_session_id"]).name("idx_offline_uss_by_usersess");
            table.index(["created_on"]).name("idx_offline_uss_createdon");
            table.index(["offline_flag", "created_on", "user_session_id"]).name("idx_offline_uss_preload");
        })
        .await
}
