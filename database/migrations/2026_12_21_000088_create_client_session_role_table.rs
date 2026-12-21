use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_session_role", |table| {
            table.string("role_id");
            table.string("client_session").length(36);
            table.primary(["client_session", "role_id"]);
            table.foreign(["client_session"]).references("client_session", ["id"]).name("fk_11b7sgqw18i532811v7o2dv76").deferrable();
        })
        .await
}
