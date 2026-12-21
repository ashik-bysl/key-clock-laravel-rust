use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("client_session_prot_mapper", |table| {
            table.string("protocol_mapper_id").length(36);
            table.string("client_session").length(36);
            table.primary(["client_session", "protocol_mapper_id"]);
            table.foreign(["client_session"]).references("client_session", ["id"]).name("fk_33a8sgqw18i532811v7o2dk89").deferrable();
        })
        .await
}
