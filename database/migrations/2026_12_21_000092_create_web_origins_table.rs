use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("web_origins", |table| {
            table.string("client_id").length(36);
            table.string("value");
            table.primary(["client_id", "value"]);
            table.index(["client_id"]).name("idx_web_orig_client");
            table.foreign(["client_id"]).references("client", ["id"]).name("fk_lojpho213xcx4wnkog82ssrfy").deferrable();
        })
        .await
}
