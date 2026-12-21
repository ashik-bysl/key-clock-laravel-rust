use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("redirect_uris", |table| {
            table.string("client_id").length(36);
            table.string("value");
            table.primary(["client_id", "value"]);
            table.index(["client_id"]).name("idx_redir_uri_client");
            table.foreign(["client_id"]).references("client", ["id"]).name("fk_1burs8pb4ouj97h5wuppahv9f").deferrable();
        })
        .await
}
